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

You need Windows x64, the Spotify desktop app and the newest [Phencord](https://phencord.com/install/).

1. Download `SpotifyPlayer-Phencord.zip` from the [latest release](https://github.com/ReeZYT/phencord-spotify-player/releases/latest) and unzip it
2. Quit Discord Phoenix completely, tray icon included
3. Run `install.cmd`
4. Start Discord and turn on **SpotifyPlayer** under User Settings > Phencord Settings > Plugins

You only do this once. To get rid of it, run `uninstall.cmd`.

## Updates

Just click update in Phencord like you always do, the player stays.

Normally a Phencord update would throw it out. So `install.cmd` changes one value in Phencord's `config.json` (`updates.github_repo`) and Phencord gets its updates from this repo instead. A [workflow](.github/workflows/build.yml) here checks every hour if there's a new Phencord, builds it with the player and puts it up as a release with the same version number. Everything else in there is the original package.

If Phencord changes something the player needs, the build fails and you just stay on your version until it's fixed. You can see that under [Issues](https://github.com/ReeZYT/phencord-spotify-player/issues). If you don't want to wait, `uninstall.cmd` gets you the original Phencord and its updates back.

## Good to know

- Normal Phencord plugins are `.wasm` files and can't draw covers or bars, so this one is built into `phencord.dll`.
- The DLL isn't signed, so Windows or your antivirus might complain. If you don't trust it, look at the workflow that built it or build it yourself.
- Client mods are against Discord's Terms of Service. Use at your own risk.

## Settings

| Setting | Default | What it does |
|---|---|---|
| Show the album | on | third line below the artist |
| Hide while paused | off | player disappears until the music plays again |

## Build it yourself

You need Rust and git. In Git Bash:

```sh
./build.sh            # newest Phencord
./build.sh v0.3.13    # or a certain one
```

Then run `install.cmd` in `dist/`.

| Path | What's in it |
|---|---|
| `plugin/session.rs` | talks to Windows' media session |
| `plugin/worker.rs` | background thread, asks for the song about once a second |
| `plugin/state.rs` | current song, keeps the time running in between |
| `plugin/view/` | layout: cover and title, progress bar, buttons |
| `plugin/host/` | draws what Phencord has no elements for |
| `hook.sh` | the few lines that change in Phencord itself |
| `setup/` | installer and uninstaller |

## License

MIT, same as Phencord. Not affiliated with Discord, Spotify or Phencord.
