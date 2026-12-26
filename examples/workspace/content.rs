//! Change this file first. Use a unique permanent key, independent of title or order.
//! For dynamic data, convert owned String fields with .into() on the worker.
use crate::model::Note;
use gpui_liquid_glass::surfaces::Scene;

pub const TITLE: &str = crate::words::label("Field Notes", "随手记");

pub fn load() -> Result<Vec<Note>, &'static str> {
    Ok(vec![
        Note {
            id: "inlet".into(),
            title: "Before the ferry arrives".into(),
            place: "North inlet".into(),
            date: "May 28".into(),
            cover: Scene::Alpine,
            body: "We carried two chairs down to the end of the pier. The planks were still damp, and the sun had only reached the windows on the far side of the inlet.\nA small wake crossed the water from left to right. We followed it with the binoculars until a seal surfaced beside the last red buoy. When the ferry came around the point, the seal had already gone.\nOn the walk back, I put a pencil mark on the chart where we had seen it. There were three older marks under my thumb.".into(),
        },
        Note {
            id: "breakwater".into(),
            title: "The blue hour".into(),
            place: "West breakwater".into(),
            date: "May 24".into(),
            cover: Scene::Tide,
            body: "At dusk the lamps on the breakwater came on one at a time. From our bench they looked like a line of beads on a slack thread.\nI set the recorder on a folded scarf. Every few seconds a stone rolled under the water and struck the next one. The microphone caught the sound more clearly than we could hear it from the bench.".into(),
        },
        Note {
            id: "flats".into(),
            title: "Tracks in the salt".into(),
            place: "Lower flats".into(),
            date: "May 19".into(),
            cover: Scene::Sunset,
            body: "A line of bird tracks crossed the salt crust. Halfway to the channel, the prints changed from walking to a short run and stopped.\nWe sketched the final six steps before the wind covered them. At the edge of the page I drew the little fan of feathers that had brushed the mud on takeoff.".into(),
        },
        Note {
            id: "channel".into(),
            title: "A second shoreline".into(),
            place: "Mill channel".into(),
            date: "May 16".into(),
            cover: Scene::Tide,
            body: "The tide had left a thin band of grass on the stone wall, almost level with the road. Further down, the same band ran across a closed gate.\nFrom the bridge the two lines met. For a moment it was easy to picture the channel full again.".into(),
        },
        Note {
            id: "ridge".into(),
            title: "Above the fog".into(),
            place: "Cedar ridge".into(),
            date: "May 12".into(),
            cover: Scene::Alpine,
            body: "The trail came out of the fog just below the first bend. Three dark tree crowns stood above a flat white surface. The tallest one had a nest in its fork.\nI waited for a bird to return. A patch of blue opened instead, wide enough to show the little road below.".into(),
        },
        Note {
            id: "lighthouse".into(),
            title: "The last window facing the western headland".into(),
            place: "Lantern point".into(),
            date: "May 8".into(),
            cover: Scene::Sunset,
            body: "The keeper left the shutters open on the west side. Long after the rocks had faded, a square of orange light stayed on the opposite wall.\nWe traced its corners in the notebook at five-minute intervals. The squares overlap like a deck of cards.".into(),
        },
        Note {
            id: "islet".into(),
            title: "Between the rocks".into(),
            place: "Gull island".into(),
            date: "May 3".into(),
            cover: Scene::Tide,
            body: "Water collected in three small basins between the rocks. The first held only sand. The second had a sprig of weed with tiny air bubbles along its stem.\nIn the last one, a crab the color of the sand disappeared under a shell before I could point it out.".into(),
        },
        Note {
            id: "north".into(),
            title: "北岸的第一场雨".into(),
            place: "North bank".into(),
            date: "Apr 29".into(),
            cover: Scene::Alpine,
            body: "雨落在北岸的时候，河心还照着太阳。我们在桥下收起地图，顺着水声找到一条藏在芦苇里的小沟。\n傍晚回程时，沟里的水已经退了。石头上留下一道弯弯的湿痕，和早上画在纸上的河道很像。".into(),
        },
    ])
}
