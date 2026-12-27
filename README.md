# Phencord Spotify Player

A Vencord-style Spotify player for Discord Phoenix. It sits right above your name and runs as a plugin for [Phencord](https://github.com/aerosstube/phencord).

![The player, open and folded](docs/screenshot.png)

Phencord already has SpotifyControls, but that's only three buttons in the settings and it never shows what's playing. I wanted the player I had in Vencord back.

<img src="docs/discord.png" width="620" alt="The whole Discord window with the player in the bottom left corner">

## Features

- Cover, title, artist, album and progress bar
- Click the bar to jump to that part of the song
- Shuffle, previous, play/pause, next and repeat (green when on)
- Fold it with the arrow, it stays folded after a restart
- Click the cover to open Spotify
- Follows your Discord theme colors
- No login and no token. It reads the same media session Windows uses for its volume flyout.

## Installation

You need Windows x64, the Spotify desktop app and **Phencord v0.3.12**.

1. Download `SpotifyPlayer-Phencord.zip` from the [latest release](https://github.com/ReeZYT/phencord-spotify-player/releases/latest) and unzip it
2. Quit Discord Phoenix completely, tray icon included
3. Run `install.cmd`
4. Start Discord and turn on **SpotifyPlayer** under User Settings > Phencord Settings > Plugins

To get rid of it, run `uninstall.cmd`. It puts the original `phencord.dll` back.

## Good to know

- Normal Phencord plugins are `.wasm` files and can't draw covers or bars, so this one replaces `phencord.dll` with a build that has the player in it. The installer backs up the original first.
- A Phencord update overwrites the DLL and the player is gone until there's a build for that version. The installer refuses to run on any other version, so it won't break your setup.
- The DLL isn't signed, so Windows or your antivirus might complain. If you don't trust it, build it yourself (see below).
- Client mods are against Discord's Terms of Service. Use at your own risk.

## Settings

| Setting | Default | What it does |
|---|---|---|
| Show the album | on | third line below the artist |
| Hide while paused | off | player disappears until the music plays again |

## Build it yourself

You need Rust and git. In Git Bash:

```sh
./build.sh
```

It clones Phencord v0.3.12, applies `phencord.patch`, copies `plugin/` into it and builds `phencord.dll` into `dist/`. Then run `install.cmd` from there.

| Path | What's in it |
|---|---|
| `plugin/session.rs` | talks to Windows' media session |
| `plugin/worker.rs` | background thread, asks for the song about once a second |
| `plugin/state.rs` | keeps the time running between two updates |
| `plugin/view.rs` | layout of the player |
| `phencord.patch` | the changes in Phencord itself: panels, images from files, registering the plugin |

## License

MIT, same as Phencord. Not affiliated with Discord, Spotify or Phencord.
