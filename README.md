<p align="center">
  <img src="https://raw.githubusercontent.com/hthoene/soulshale/dev/docs/assets/logo.svg" width="96" alt="Soulshale logo">
</p>

<h1 align="center">Soulshale Distant</h1>

<p align="center">
  <b>See the land far beyond the view distance.</b><br>
  A native Soulshale plugin that sends far-away terrain to players with the Distant Horizons mod (3.4).
</p>

<p align="center">
  <a href="https://github.com/hthoene/soulshale-distant/actions/workflows/check.yml?query=branch%3Amain"><img src="https://img.shields.io/github/actions/workflow/status/hthoene/soulshale-distant/check.yml?branch=main&label=check&logo=github" alt="Check status on main"></a>
  <a href="https://github.com/hthoene/soulshale-distant/releases"><img src="https://img.shields.io/github/v/release/hthoene/soulshale-distant?include_prereleases&sort=semver&label=release" alt="Latest release"></a>
  <img src="https://img.shields.io/badge/Distant%20Horizons-3.4%20(protocol%2017)-62b47a" alt="Distant Horizons 3.4, protocol 17">
  <img src="https://img.shields.io/badge/plugin%20API-1.0-dea584" alt="Plugin API 1.0">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/hthoene/soulshale-distant?color=blue" alt="License: Apache 2.0"></a>
</p>

<p align="center">
  <a href="https://github.com/hthoene/soulshale"><img src="https://img.shields.io/badge/server-Soulshale-e2ac3f" alt="Soulshale"></a>
  <a href="https://docs.soulshale.org"><img src="https://img.shields.io/badge/docs-docs.soulshale.org-e2ac3f" alt="Documentation"></a>
  <a href="https://discord.soulshale.org"><img src="https://img.shields.io/badge/Discord-join-5865f2?logo=discord&logoColor=white" alt="Discord"></a>
</p>

<p align="center">
  <a href="#features">Features</a> ·
  <a href="#installation">Installation</a> ·
  <a href="#configuration">Configuration</a> ·
  <a href="#building-from-source">Building</a> ·
  <a href="https://github.com/hthoene/soulshale-distant/releases">Downloads</a>
</p>

For servers whose players use the [Distant Horizons](https://modrinth.com/mod/distanthorizons)
client mod. The plugin speaks the mod's server protocol (protocol 17, the mod's 3.4 releases) and
answers its requests from the world, so players see the land far beyond the view distance.
Players without the mod cost nothing.

## Features

- **Terrain from the world.** Sections of 4 × 4 chunks, nearest first, from loaded chunks as they
  are now and from saved chunks as they are saved. The plugin never changes a chunk.
- **Generates missing land.** Chunks a requested section misses are generated in the background
  after the chunks players need, exactly as for players, within their own limits
  (`generate-chunks-per-second`). Turn `generate` off to send only land that exists.
- **Compact.** Columns end 16 blocks below the ground by default (about a third of the bytes);
  `underground` sends whole columns, caves included.
- **Live updates.** Placed and broken blocks, and every other change once the world saved it,
  reach the players near it.
- **Sync.** Terrain a player's mod keeps from earlier visits is sent again only when it changed.
- **Off the tick.** Built on the plugin's own threads, bounded per player and in total, with a
  bandwidth limit per player. Sleep-safe: without players nothing runs.
- **Faster on a quiet server.** While the server has room, distant terrain is built and
  generated faster (`adaptive`); under load it is back at its limits at once, and the chunks
  players need always come first.

## Installation

1. Download `soulshale-<version>-mc<minecraft>-distant.soul` from the
   [releases](https://github.com/hthoene/soulshale-distant/releases) whose version matches your
   Soulshale server (tag `v<version>+mc<minecraft>`). One package holds the plugin for Linux
   (x86_64, arm64), Windows (x86_64) and macOS (arm64, x86_64).
   Releases start with Beta.35; through Beta.34 the package is in the
   [server release](https://github.com/hthoene/soulshale/releases).
2. Put it into the server's `plugins/` folder and restart the server. Players with the mod see
   "Server has full DH support" in its debug screen once they joined.

Plugins need `plugins.enabled` (on by default). On Linux the server starts `soulshale-gnu` for
them, which the server's release archive holds. Players need nothing beyond the mod's defaults;
clients of another mod version get a message which version this server speaks.

> **The world's files grow** with every generated chunk: a player who looks around everywhere
> within the default `radius` of 256 chunks has up to about 200,000 chunks generated (1 to 2 GB
> for the overworld). Lower `radius` or `generate-chunks-per-second`, or set `generate = false`
> and pregenerate the area you want visible (`/soulshale pregen start`).

### Verify a download

Each release has `SHA256SUMS`, a keyless Sigstore signature of it and a build provenance
attestation:

```sh
sha256sum -c SHA256SUMS
cosign verify-blob --bundle SHA256SUMS.sigstore.json \
  --certificate-identity https://github.com/hthoene/soulshale-distant/.github/workflows/release.yml@refs/heads/main \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com SHA256SUMS
gh attestation verify soulshale-*-distant.soul --repo hthoene/soulshale-distant
```

## Configuration

`plugins/soulshale-distant/config.toml` is written with every key and its explanation on the
first start. Changes take effect after a restart. The mod's own settings may ask for less, never
for more.

| Key | Default | What |
|---|---|---|
| `radius` | `256` | How far players get distant terrain, in chunks (16 to 4096). |
| `requests-per-player` | `20` | Sections a player may have waiting at once (1 to 100). |
| `bandwidth` | `500` | Kilobytes per second to each player; `0` = no limit. |
| `threads` | `2` | Threads that build distant terrain (1 to 16); with `adaptive` while the server is busy. |
| `queue` | `256` | Sections waiting to be built, over all players (16 to 4096). |
| `underground` | `false` | Send whole columns, caves included (about three times the bytes). |
| `updates` | `true` | Push changed terrain to players near it. |
| `update-radius` | `128` | How far changed terrain is pushed, in chunks (16 to 4096). |
| `update-interval` | `10` | Seconds between pushes of changed terrain (1 to 600). |
| `sync` | `true` | The mod may ask whether terrain it keeps from earlier visits changed. |
| `sync-requests-per-player` | `4` | Such questions a player may have waiting at once (1 to 100). |
| `generate` | `true` | Generate the chunks a requested section misses. |
| `generate-chunks-per-second` | `32` | Chunks generated per second, over all players (1 to 1000); with `adaptive` while the server is busy. About what one player flying with elytra makes the server generate. |
| `generate-sections-per-player` | `4` | Sections a player may have waiting for generation (1 to 100). |
| `generate-sections` | `16` | Sections waiting for generation, over all players (1 to 1024). |
| `adaptive` | `true` | Use more of the server while it has room (ticks under 30 % of their time, the world keeps up with the chunks asked for): up to `max-threads` and `max-generate-chunks-per-second`; back at the limits above as soon as the ticks take more than 40 % or one is late. |
| `max-threads` | `4` | Threads that build distant terrain while the server has room (1 to 16). |
| `max-generate-chunks-per-second` | `320` | Chunks generated per second while the server has room (1 to 1000); what one player's mod asks for at most. |
| `debug` | `false` | Log every message to and from the mod, to find out why a player gets no terrain. |

Costs, timings and details:
[distant terrain guide](https://github.com/hthoene/soulshale/blob/dev/docs/distant.md).

The plugin has no commands.

## Building from source

```sh
cargo build --locked --release
```

The toolchain is pinned in `rust-toolchain.toml`; the plugin SDK `soulshale-plugin` (and
`soulshale-nbt`) is pinned to a commit of [Soulshale](https://github.com/hthoene/soulshale) in
`Cargo.toml`. Put `plugin.toml` and the library from `target/release/`
(`libsoulshale_distant.so`, `soulshale_distant.dll` or `libsoulshale_distant.dylib`) into
`plugins/soulshale-distant/` of the server folder.

## License

Licensed under the [Apache License, Version 2.0](LICENSE); see [NOTICE](NOTICE).

Soulshale is not an official Minecraft product and is not approved by or associated with Mojang
or Microsoft.
