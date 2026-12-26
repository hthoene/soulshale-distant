//! Functions for plugins that connect AI agents: `soulshale-distant:tools`.

use std::sync::Arc;

use soulshale_plugin::calls::tools::{Reply, Tool};
use soulshale_plugin::prelude::*;
use soulshale_plugin::{Concurrent, data};

use crate::DistantPlugin;
use crate::options::Options;

/// Offers them.
pub(crate) fn offer(load: &mut Load<DistantPlugin, Concurrent>, options: Options) -> Result<()> {
    let options = Arc::new(options);
    let read = Arc::clone(&options);
    let schema = options.schema(include_str!("../config.toml"));
    load.offer_tools()
        .guide(
            "The plugin sends players with the Distant Horizons mod terrain far beyond the view \
             distance. A section is 4 by 4 chunks. Changed settings count after a restart of the \
             server. More distance and generation make the world bigger on the disk.",
        )
        .tool(
            Tool::read(
                "get_status",
                "Tells how busy the distant terrain is: how many players get it, how many \
                 sections wait to be built or for new chunks, and how many chunks are being \
                 generated for it.",
            ),
            |this, _ctx, _call| {
                let s = this.service.status();
                let count = |n: usize| i64::try_from(n).unwrap_or(i64::MAX);
                Ok(Reply::done(data!({
                    "players": count(s.players),
                    "sections_waiting": count(s.sections_waiting),
                    "sections_generating": count(s.sections_generating),
                    "chunks_generating": count(s.chunks_generating),
                })))
            },
        )
        .tool(
            Tool::read(
                "get_settings",
                "Tells the settings of the distant terrain in force, and under after_restart \
                 those that will be different after a restart.",
            ),
            move |_this, _ctx, _call| Ok(Reply::done(read.list())),
        )
        .tool(
            Tool::change(
                "change_settings",
                "Changes settings of the distant terrain in config.toml, such as its distance or \
                 whether it generates land nobody has visited. They count after a restart of the \
                 server. Name only the settings to change. Answers the old and the new values.",
            )
            .undo()
            .input(schema),
            move |_this, _ctx, call| options.change(call.caller(), call.data()),
        )
        .later_on(Owner::Background)
        .register()?;
    Ok(())
}
