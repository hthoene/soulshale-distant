<p align="center">
  <img src="https://raw.githubusercontent.com/hthoene/soulshale/dev/docs/assets/logo.svg" width="96" alt="Soulshale logo">
</p>

<h1 align="center">Soulshale Distant</h1>

<p align="center">
  <b>See the land far beyond the view distance.</b><br>
  A Soulshale plugin that sends far-away terrain to players with the Distant Horizons mod.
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
  <a href="#install">Install</a> ·
  <a href="#settings">Settings</a> ·
  <a href="https://github.com/hthoene/soulshale-distant/releases">Downloads</a>
</p>

Players with the [Distant Horizons](https://modrinth.com/mod/distanthorizons) mod see mountains and
coasts up to 256 chunks away. The plugin sends them this land, and changes such as new buildings
follow after a few seconds. Players without the mod play as usual.

> **Your world gets bigger.** By default the plugin also generates land that nobody has visited. One player
> who looks around everywhere can add 1 to 2 GB to the overworld. If you do not want that, set
> `generate = false` or a smaller `radius` in the settings.

## Install

Players need the [Distant Horizons](https://modrinth.com/mod/distanthorizons) mod, version **3.4**. Its default settings are fine.

1. Download the `.soul` file from the [releases](https://github.com/hthoene/soulshale-distant/releases). **Take the
   release with the same version as your server**; `/soulshale version` shows it. One file works on Linux,
   Windows and macOS (64-bit).
2. Put it into the `plugins/` folder of your server and restart the server.

**It works when** a player with the mod joins and the debug screen of the mod says
"Server has full DH support".

## Settings

The first start writes `plugins/soulshale-distant/config.toml`, where every setting is explained. Change what you
need and restart the server. The settings of the mod can ask for less, never for more.

<details>
<summary>All settings</summary>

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

</details>

The plugin has no commands.

**In the browser:** with a panel such as [SoulPanel](https://github.com/hthoene/SoulPanel) you change the
settings on a page, with the explanation of each one beside it. They are written to `config.toml` and count
after a restart. Without a panel nothing changes.

## AI agents

An AI agent can read and change the settings for you. You need a plugin that connects AI agents to your
server; it finds these functions by itself:

| Function | What | Kind |
|---|---|---|
| `get_status` | How many players get distant terrain, and how much waits | reads |
| `get_settings` | The settings | reads |
| `change_settings` | Changes settings | changes |

Changed settings are written to `config.toml` with the limits of the table above and count after a
restart.

`change_settings` is locked for WebAssembly plugins until you allow it:
`/wasm grant <plugin> plugins.call.soulshale-distant:tools`. Native and Paper plugins can always call it.

## More

- [Guide: distant terrain](https://docs.soulshale.org/guides/distant-terrain)
- [Technical reference: costs and limits](https://github.com/hthoene/soulshale/blob/main/docs/distant.md)
- Questions: [Discord](https://discord.soulshale.org)
- Problems: [issues](https://github.com/hthoene/soulshale-distant/issues)

<details>
<summary>Check a download</summary>

Each release has the checksums `SHA256SUMS`, a Sigstore signature of them and a build provenance attestation:

```sh
sha256sum -c SHA256SUMS
cosign verify-blob --bundle SHA256SUMS.sigstore.json \
  --certificate-identity https://github.com/hthoene/soulshale-distant/.github/workflows/release.yml@refs/heads/main \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com SHA256SUMS
gh attestation verify soulshale-*-distant.soul --repo hthoene/soulshale-distant
```

</details>

<details>
<summary>Build it yourself</summary>

```sh
cargo build --locked --release
```

The toolchain is pinned in `rust-toolchain.toml`; the plugin SDK `soulshale-plugin` (and
`soulshale-nbt`) is pinned to a commit of [Soulshale](https://github.com/hthoene/soulshale) in
`Cargo.toml`. Put `plugin.toml` and the library from `target/release/`
(`libsoulshale_distant.so`, `soulshale_distant.dll` or `libsoulshale_distant.dylib`) into
`plugins/soulshale-distant/` of the server folder.

</details>

## License

Licensed under the [Apache License, Version 2.0](LICENSE); see [NOTICE](NOTICE).

Soulshale is not an official Minecraft product and is not approved by or associated with Mojang
or Microsoft.
