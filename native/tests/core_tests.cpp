#include "core/PushTimeline.h"
#include "core/Segment.h"

#include <cmath>
#include <cstdlib>
#include <iostream>

namespace {
void require(bool condition, char const* message) {
    if (!condition) {
        std::cerr << "FAIL: " << message << '\n';
        std::exit(1);
    }
}

bool near(float a, float b, float tolerance = 0.0001f) {
    return std::fabs(a - b) <= tolerance;
}
}

int main() {
    using namespace optipiston::core;

    Segment segment{100, 0.0f, 1.0f, 4.0, 4.0};
    require(near(segmentValue(segment, 100.0), 0.0f), "segment starts at its source");
    require(near(segmentValue(segment, 101.0), 0.25f), "segment interpolates fractionally");
    require(near(segmentValue(segment, 102.0), 0.5f), "segment reaches half progress");
    require(near(segmentValue(segment, 104.0), 1.0f), "segment reaches destination");

    PushTimeline timeline;
    timeline.start(7, segment, false);
    require(timeline.state() == PushState::Animating, "new push starts animating");
    require(timeline.drawer(1) == PushDrawer::Proxy, "proxy owns the visual during animation");
    require(!timeline.meshSuppressed(), "unlanded cell does not suppress a world mesh");

    timeline.blockLanded();
    require(timeline.meshSuppressed(), "landed cell stays hidden while the visual is active");
    require(timeline.visualEnded(104.0), "finished landed visual requests a mesh handoff");
    require(timeline.state() == PushState::Landing, "handoff enters landing state");
    timeline.meshCommitted(10, false);
    require(timeline.awaitingShow(), "committed mesh waits until visible");
    timeline.meshShown(11);
    timeline.frameAdvanced(12);
    require(timeline.state() == PushState::Done, "visible mesh completes handoff");
    require(timeline.drawer(13) == PushDrawer::Mesh, "world mesh owns the block after handoff");

    Segment shortSegment{200, 0.0f, 1.0f, 2.0, 4.0};
    require(near(segmentValue(shortSegment, 201.0), 0.5f), "two-tick setting keeps fractional render interpolation");

    std::cout << "PistonMotion native core tests passed.\n";
    return 0;
}
