#![allow(unsafe_code)]

use std::{
    collections::HashMap,
    ffi::c_void,
    mem,
    ptr,
    sync::{
        LazyLock, Mutex, PoisonError,
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
    },
    time::Instant,
};

use amml_sdk::{AmmlMod, Api, DetourGuard, HookHandle, Logger, SdkError, amml_detour, amml_mod};

const MOD_ID: &str = "@zakii360/pistonmotion";

// Bedrock 26.70.1 class layout, derived from the public BlockActor,
// VanillaBlockActor and PistonBlockActor declarations.
const PISTON_PROGRESS_OFFSET: usize = 0xFC;
const PISTON_LAST_PROGRESS_OFFSET: usize = 0x100;

// BaseActorRenderContext on 26.70.1:
// mImpl is at +0xA8; Impl::mCameraTargetPosition is at +0x20.
static BLOCK_ACTOR_POSITION_OFFSET: AtomicUsize = AtomicUsize::new(0);
static RENDER_CONTEXT_IMPL_OFFSET: AtomicUsize = AtomicUsize::new(0);
const RENDER_IMPL_CAMERA_TARGET_OFFSET: usize = 0x20;

const BLOCK_ACTOR_TYPE_PISTON_ARM: u8 = 18;
const BLOCK_ACTOR_TYPE_MOVING_BLOCK: u8 = 19;

// Smaller values follow the target more closely. These are visual time constants,
// not game ticks, so the filter behaves consistently at different frame rates.
const POSITION_TIME_CONSTANT_SECONDS: f32 = 0.022;
const ARM_TIME_CONSTANT_SECONDS: f32 = 0.022;

static FRAME_ID: AtomicU64 = AtomicU64::new(0);
static SAW_FRAME_RENDER: AtomicBool = AtomicBool::new(false);
static SAW_MOVING_BLOCK: AtomicBool = AtomicBool::new(false);
static SAW_PISTON_ARM: AtomicBool = AtomicBool::new(false);
static LOGGER: std::sync::OnceLock<Logger> = std::sync::OnceLock::new();
static LAST_PRUNE_FRAME: AtomicU64 = AtomicU64::new(0);

static HOOKS: Mutex<Vec<HookHandle>> = Mutex::new(Vec::new());
static POSITION_TRACKS: LazyLock<Mutex<HashMap<[i32; 3], VecTrack>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static ARM_TRACKS: LazyLock<Mutex<HashMap<[i32; 3], FloatTrack>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct Vec3 {
    x: f32,
    y: f32,
    z: f32,
}

impl Vec3 {
    fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
            z: self.z + other.z,
        }
    }

    fn sub(self, other: Self) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
        }
    }

    fn lerp(self, target: Self, amount: f32) -> Self {
        Self {
            x: self.x + (target.x - self.x) * amount,
            y: self.y + (target.y - self.y) * amount,
            z: self.z + (target.z - self.z) * amount,
        }
    }

    fn finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }
}

struct VecTrack {
    value: Vec3,
    last_frame: u64,
    last_update: Instant,
}

struct FloatTrack {
    value: f32,
    last_frame: u64,
    last_update: Instant,
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn smoothing_amount(elapsed: f32, time_constant: f32) -> f32 {
    if !elapsed.is_finite() || elapsed <= 0.0 {
        return 0.0;
    }
    let dt = elapsed.clamp(0.001, 0.100);
    (1.0 - (-dt / time_constant).exp()).clamp(0.0, 1.0)
}

fn smooth_world_position(cell: [i32; 3], frame: u64, target: Vec3) -> Vec3 {
    let now = Instant::now();
    let mut tracks = lock(&POSITION_TRACKS);
    let track = tracks.entry(cell).or_insert_with(|| VecTrack {
        value: target,
        last_frame: frame,
        last_update: now,
    });

    if track.last_frame != frame {
        let elapsed = now.duration_since(track.last_update).as_secs_f32();
        let amount = smoothing_amount(elapsed, POSITION_TIME_CONSTANT_SECONDS);
        track.value = track.value.lerp(target, amount);
        track.last_frame = frame;
        track.last_update = now;
    }

    track.value
}

fn smooth_arm_progress(cell: [i32; 3], frame: u64, last: f32, current: f32) -> f32 {
    let now = Instant::now();
    let initial = if (current - last).abs() > 0.0001 { last } else { current };
    let mut tracks = lock(&ARM_TRACKS);
    let track = tracks.entry(cell).or_insert_with(|| FloatTrack {
        value: initial,
        last_frame: frame,
        last_update: now,
    });

    if track.last_frame != frame {
        let elapsed = now.duration_since(track.last_update).as_secs_f32();
        let amount = smoothing_amount(elapsed, ARM_TIME_CONSTANT_SECONDS);
        track.value += (current - track.value) * amount;
        track.value = track.value.clamp(0.0, 1.0);
        track.last_frame = frame;
        track.last_update = now;
    }

    track.value
}

fn log_first_draw(flag: &AtomicBool, message: &str) {
    if !flag.swap(true, Ordering::AcqRel) {
        if let Some(logger) = LOGGER.get() {
            logger.info(message);
        }
    }
}

fn prune_tracks(frame: u64) {
    let previous = LAST_PRUNE_FRAME.load(Ordering::Relaxed);
    if frame.saturating_sub(previous) < 120
        || LAST_PRUNE_FRAME
            .compare_exchange(previous, frame, Ordering::Relaxed, Ordering::Relaxed)
            .is_err()
    {
        return;
    }

    let oldest = frame.saturating_sub(8);
    lock(&POSITION_TRACKS).retain(|_, track| track.last_frame >= oldest);
    lock(&ARM_TRACKS).retain(|_, track| track.last_frame >= oldest);
}

// IVanillaRenderBlockActorComponent's first virtual is getBlockActor()
// and its fourth virtual is getBlockActorType().
unsafe fn block_actor_from_component(component: usize) -> Option<(usize, u8)> {
    if component == 0 {
        return None;
    }

    let vtable = unsafe { ptr::read_unaligned(component as *const usize) };
    if vtable == 0 {
        return None;
    }

    let get_actor_address = unsafe { ptr::read_unaligned(vtable as *const usize) };
    let get_type_address = unsafe { ptr::read_unaligned((vtable as *const usize).add(3)) };
    if get_actor_address == 0 || get_type_address == 0 {
        return None;
    }

    let get_actor: unsafe extern "C" fn(usize) -> usize =
        unsafe { mem::transmute(get_actor_address) };
    let get_type: unsafe extern "C" fn(usize) -> u8 =
        unsafe { mem::transmute(get_type_address) };

    let actor = unsafe { get_actor(component) };
    if actor == 0 {
        return None;
    }

    Some((actor, unsafe { get_type(component) }))
}

unsafe fn camera_target_position(render_context: usize) -> Option<Vec3> {
    if render_context == 0 {
        return None;
    }

    let impl_offset = RENDER_CONTEXT_IMPL_OFFSET.load(Ordering::Relaxed);
    if impl_offset == 0 {
        return None;
    }
    let impl_pointer = unsafe {
        ptr::read_unaligned(
            (render_context + impl_offset) as *const usize
        )
    };
    if impl_pointer == 0 {
        return None;
    }

    let target = unsafe {
        ptr::read_unaligned(
            (impl_pointer + RENDER_IMPL_CAMERA_TARGET_OFFSET) as *const Vec3
        )
    };
    target.finite().then_some(target)
}

struct PistonProgressRestore {
    actor: usize,
    old_progress: f32,
    old_last_progress: f32,
}

impl PistonProgressRestore {
    unsafe fn install(actor: usize, value: f32) -> Option<Self> {
        if actor == 0 || !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return None;
        }

        let progress_address = actor + PISTON_PROGRESS_OFFSET;
        let last_address = actor + PISTON_LAST_PROGRESS_OFFSET;

        let old_progress = unsafe {
            ptr::read_unaligned(progress_address as *const f32)
        };
        let old_last_progress = unsafe {
            ptr::read_unaligned(last_address as *const f32)
        };

        // Fail closed when these bytes do not look like piston interpolation state.
        if !old_progress.is_finite()
            || !old_last_progress.is_finite()
            || !(-0.05..=1.05).contains(&old_progress)
            || !(-0.05..=1.05).contains(&old_last_progress)
        {
            return None;
        }

        unsafe {
            ptr::write_unaligned(progress_address as *mut f32, value);
            ptr::write_unaligned(last_address as *mut f32, value);
        }

        Some(Self {
            actor,
            old_progress,
            old_last_progress,
        })
    }
}

impl Drop for PistonProgressRestore {
    fn drop(&mut self) {
        unsafe {
            ptr::write_unaligned(
                (self.actor + PISTON_PROGRESS_OFFSET) as *mut f32,
                self.old_progress,
            );
            ptr::write_unaligned(
                (self.actor + PISTON_LAST_PROGRESS_OFFSET) as *mut f32,
                self.old_last_progress,
            );
        }
    }
}

amml_detour!(pub mod render_level(
    this: usize,
    screen_context: usize,
    frame_render_object: usize
) -> () |original| {
    let frame = FRAME_ID.fetch_add(1, Ordering::Relaxed) + 1;
    if !SAW_FRAME_RENDER.swap(true, Ordering::AcqRel) {
        if let Some(logger) = LOGGER.get() {
            logger.info("LevelRenderer.renderLevel detour is active.");
        }
    }
    prune_tracks(frame);
    original(this, screen_context, frame_render_object);
});

amml_detour!(pub mod block_actor_render(
    dispatcher: usize,
    render_context: usize,
    render_source: usize,
    render_component: usize,
    block: usize,
    render_position: usize,
    world_position: usize,
    render_alpha_layer: usize,
    forced_material: usize,
    forced_texture: usize,
    breaking_amount: usize,
    render_metadata: usize
) -> () |original| {
    let frame = FRAME_ID.load(Ordering::Relaxed);

    let Some((actor, actor_type)) = (unsafe {
        block_actor_from_component(render_component)
    }) else {
        original(
            dispatcher, render_context, render_source, render_component, block,
            render_position, world_position, render_alpha_layer, forced_material,
            forced_texture, breaking_amount, render_metadata
        );
        return;
    };

    if actor_type == BLOCK_ACTOR_TYPE_MOVING_BLOCK
        && render_position != 0
        && world_position != 0
    {
        log_first_draw(&SAW_MOVING_BLOCK, "Vanilla MovingBlockActor reached; position smoothing is active.");
        let Some(camera_target) = (unsafe {
            camera_target_position(render_context)
        }) else {
            original(
                dispatcher, render_context, render_source, render_component, block,
                render_position, world_position, render_alpha_layer, forced_material,
                forced_texture, breaking_amount, render_metadata
            );
            return;
        };

        let cell = unsafe {
            ptr::read_unaligned(world_position as *const [i32; 3])
        };
        let native_relative = unsafe {
            ptr::read_unaligned(render_position as *const Vec3)
        };
        if !native_relative.finite() {
            original(
                dispatcher, render_context, render_source, render_component, block,
                render_position, world_position, render_alpha_layer, forced_material,
                forced_texture, breaking_amount, render_metadata
            );
            return;
        }

        // The dispatcher receives camera-relative coordinates. Filter the world-space
        // position instead, then subtract this frame's camera target again.
        let native_world = native_relative.add(camera_target);
        if !native_world.finite() {
            original(
                dispatcher, render_context, render_source, render_component, block,
                render_position, world_position, render_alpha_layer, forced_material,
                forced_texture, breaking_amount, render_metadata
            );
            return;
        }
        let smooth_world = smooth_world_position(cell, frame, native_world);
        let smooth_relative = smooth_world.sub(camera_target);

        original(
            dispatcher, render_context, render_source, render_component, block,
            &smooth_relative as *const Vec3 as usize, world_position,
            render_alpha_layer, forced_material, forced_texture, breaking_amount,
            render_metadata
        );
        return;
    }

    if actor_type == BLOCK_ACTOR_TYPE_PISTON_ARM {
        log_first_draw(&SAW_PISTON_ARM, "Vanilla PistonBlockActor reached; arm progress smoothing is active.");
        let current = unsafe {
            ptr::read_unaligned(
                (actor + PISTON_PROGRESS_OFFSET) as *const f32
            )
        };
        let last = unsafe {
            ptr::read_unaligned(
                (actor + PISTON_LAST_PROGRESS_OFFSET) as *const f32
            )
        };

        if current.is_finite()
            && last.is_finite()
            && (-0.05..=1.05).contains(&current)
            && (-0.05..=1.05).contains(&last)
        {
            let position_offset = BLOCK_ACTOR_POSITION_OFFSET.load(Ordering::Relaxed);
            if position_offset == 0 {
                original(
                    dispatcher, render_context, render_source, render_component, block,
                    render_position, world_position, render_alpha_layer, forced_material,
                    forced_texture, breaking_amount, render_metadata
                );
                return;
            }
            let piston_cell = unsafe {
                ptr::read_unaligned(
                    (actor + position_offset) as *const [i32; 3]
                )
            };
            let smooth = smooth_arm_progress(piston_cell, frame, last, current);
            let restore = unsafe {
                PistonProgressRestore::install(actor, smooth)
            };
            original(
                dispatcher, render_context, render_source, render_component, block,
                render_position, world_position, render_alpha_layer, forced_material,
                forced_texture, breaking_amount, render_metadata
            );
            drop(restore);
            return;
        }
    }

    original(
        dispatcher, render_context, render_source, render_component, block,
        render_position, world_position, render_alpha_layer, forced_material,
        forced_texture, breaking_amount, render_metadata
    );
});

pub struct PistonMotionMod;

impl AmmlMod for PistonMotionMod {
    const NAMESPACE: &'static str = "zakii360";
    const NAME: &'static str = "pistonmotion";

    fn enable(api: &Api) -> Result<(), SdkError> {
        let frame_target = api.resolve("LevelRenderer.renderLevel")?;
        let dispatcher_target = api.resolve("BlockActorRenderDispatcher.render")?;
        let render_context_impl = api.resolve("BaseActorRenderContext.mImpl")? as usize;
        let block_actor_position = api.resolve("BlockActor.mPosition")? as usize;
        if render_context_impl == 0 || render_context_impl > 0x1000
            || block_actor_position == 0 || block_actor_position > 0x1000
        {
            return Err(SdkError::Mod("AMML returned an invalid Bedrock field offset".to_string()));
        }
        RENDER_CONTEXT_IMPL_OFFSET.store(render_context_impl, Ordering::Release);
        BLOCK_ACTOR_POSITION_OFFSET.store(block_actor_position, Ordering::Release);

        let mut installed = Vec::with_capacity(2);

        let frame_hook = unsafe {
            api.hook(
                frame_target,
                render_level::detour as *const c_void,
                500,
                render_level::GUARD.original(),
            )
        }?;
        installed.push(frame_hook);

        match unsafe {
            api.hook(
                dispatcher_target,
                block_actor_render::detour as *const c_void,
                500,
                block_actor_render::GUARD.original(),
            )
        } {
            Ok(handle) => installed.push(handle),
            Err(error) => {
                for handle in installed.drain(..).rev() {
                    let _ = api.unhook(handle);
                }
                return Err(error);
            }
        }

        *lock(&HOOKS) = installed;

        let logger = Logger::new(api, MOD_ID);
        let _ = LOGGER.set(logger.clone());
        logger.info("PistonMotion renderer hooks installed.");
        logger.info(&format!("Resolved Bedrock layout offsets: BaseActorRenderContext::mImpl={render_context_impl:#x}, BlockActor::mPosition={block_actor_position:#x}, PistonBlockActor progress={PISTON_PROGRESS_OFFSET:#x}/{PISTON_LAST_PROGRESS_OFFSET:#x}."));
        logger.info("Vanilla piston arms and vanilla moving blocks are being rendered with a time-based visual filter.");
        Ok(())
    }

    fn disable(api: &Api) {
        let mut handles = lock(&HOOKS);
        for handle in handles.drain(..).rev() {
            if let Err(error) = api.unhook(handle) {
                Logger::new(api, MOD_ID).warn(&format!("could not remove a render hook: {error}"));
            }
        }
        Logger::new(api, MOD_ID).info("PistonMotion renderer hooks removed.");
    }
}

amml_mod!(PistonMotionMod);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoothing_amount_is_time_based_and_bounded() {
        assert!(smoothing_amount(0.0, POSITION_TIME_CONSTANT_SECONDS) == 0.0);
        assert!(smoothing_amount(0.016, POSITION_TIME_CONSTANT_SECONDS) > 0.0);
        assert!(smoothing_amount(0.016, POSITION_TIME_CONSTANT_SECONDS) < 1.0);
        let nearly_done = smoothing_amount(1.0, POSITION_TIME_CONSTANT_SECONDS);
        assert!(nearly_done > 0.98 && nearly_done < 1.0);
    }

    #[test]
    fn vector_lerp_reaches_target() {
        let source = Vec3 { x: 0.0, y: 0.0, z: 0.0 };
        let target = Vec3 { x: 1.0, y: 2.0, z: 3.0 };
        let midpoint = source.lerp(target, 0.5);
        assert_eq!(midpoint.x, 0.5);
        assert_eq!(midpoint.y, 1.0);
        assert_eq!(midpoint.z, 1.5);
    }
}
