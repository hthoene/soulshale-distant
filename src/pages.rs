//! What the page with the settings shows.

use crate::panel::{Field, Page, Section};

pub(crate) const PAGE: Page = Page {
    title: "Distant terrain",
    help: "Far-away terrain for players with the Distant Horizons mod.",
    sections: &[
        Section {
            id: "terrain",
            title: "Terrain",
            fields: &[
                Field {
                    unit: "chunks",
                    mark: "careful",
                    ..Field::new("radius", "Distance")
                },
                Field::new("underground", "Terrain deep below the ground"),
                Field::new("requests-per-player", "Sections a player may wait for"),
                Field {
                    unit: "KB/s",
                    ..Field::new("bandwidth", "Most data for each player")
                },
                Field::new("queue", "Sections waiting for all players"),
                Field {
                    mark: "careful",
                    ..Field::new("threads", "Threads")
                },
            ],
        },
        Section {
            id: "changes",
            title: "Changed terrain",
            fields: &[
                Field::new("updates", "Send changed terrain"),
                Field {
                    unit: "chunks",
                    ..Field::new("update-radius", "Distance for changed terrain")
                },
                Field {
                    unit: "seconds",
                    ..Field::new("update-interval", "Time between two sendings")
                },
                Field::new("sync", "Answer whether kept terrain has changed"),
                Field::new(
                    "sync-requests-per-player",
                    "Such questions a player may have waiting",
                ),
            ],
        },
        Section {
            id: "generation",
            title: "New chunks",
            fields: &[
                Field {
                    mark: "careful",
                    ..Field::new("generate", "Generate missing chunks")
                },
                Field {
                    mark: "careful",
                    ..Field::new("generate-chunks-per-second", "Chunks generated per second")
                },
                Field::new(
                    "generate-sections-per-player",
                    "Sections a player may wait for to be generated",
                ),
                Field::new(
                    "generate-sections",
                    "Sections waiting to be generated for all players",
                ),
            ],
        },
        Section {
            id: "room",
            title: "While the server has room",
            fields: &[
                Field::new("adaptive", "Use more of the server"),
                Field {
                    mark: "careful",
                    ..Field::new("max-threads", "Most threads")
                },
                Field {
                    mark: "careful",
                    ..Field::new(
                        "max-generate-chunks-per-second",
                        "Most chunks generated per second",
                    )
                },
            ],
        },
        Section {
            id: "problems",
            title: "Finding problems",
            fields: &[Field::new("debug", "Log every message")],
        },
    ],
};
