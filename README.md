# Phencord Spotify Player

A Vencord-style Spotify player for Discord Phoenix. It sits right above your name and runs as a plugin for [Phencord](https://github.com/aerosstube/phencord).

![The player, open and folded](docs/player.png)

Phencord already has SpotifyControls, but that's only three buttons in the settings and it never shows what's playing. I wanted the player I had in Vencord back.

<img src="docs/window.png" width="620" alt="The whole Discord window with the player in the bottom left corner">

## Features

- Cover, title, artist, album and progress bar
- Lyrics that run along with the song, the current word is green
- Click the bar to jump to that part of the song
- Volume of Spotify itself, the one in Windows stays as it is. Click the speaker to mute, put the mouse on it for the slider
- Shuffle, previous, play/pause, next and repeat (green when on)
- Fold it with the arrow, it stays folded after a restart
- Click the cover to open Spotify
- Follows your Discord theme colors
- Also works when Spotify runs on your phone or any other device
- No extra login

## Installation

You need Windows x64 and the newest [Phencord](https://phencord.com/install/).

1. Download `SpotifyPlayer-Phencord.zip` from the [latest release](https://github.com/ReeZYT/phencord-spotify-player/releases/latest) and unzip it
2. Quit Discord Phoenix completely, tray icon included
3. Run `install.cmd`
4. Start Discord and turn on **SpotifyPlayer** under User Settings > Phencord Settings > Plugins

You only do this once. To get rid of it, run `uninstall.cmd`.

## Updates

Just click update in Phencord like you always do, the player stays.

Normally a Phencord update would throw it out. So `install.cmd` changes one value in Phencord's `config.json` (`updates.github_repo`) and Phencord gets its updates from this repo instead. A [workflow](.github/workflows/build.yml) here checks every hour if there's a new Phencord, builds it with the player and puts it up as a release with the same version number. Everything else in there is the original package.

If Phencord changes something the player needs, the build fails and you just stay on your version until it's fixed. You can see that under [Issues](https://github.com/ReeZYT/phencord-spotify-player/issues). If you don't want to wait, `uninstall.cmd` gets you the original Phencord and its updates back.

## Where the song comes from

If Spotify is playing on your PC, the player reads the same media session Windows uses for its volume flyout. That's instant and needs no internet.

For everything else it uses the Spotify account you linked in Discord (User Settings > Connections), like Vencord does. Discord hands out a token for it, the player keeps that in memory only and sends it to nobody but Spotify. Discord tells the player right away when the song on your phone changes. The buttons need Spotify Premium there, that's a limit of Spotify.

Windows only knows its own volume, not the one in Spotify. So the volume slider always goes through that account too, even for Spotify on your PC, and needs Premium as well. Some devices, like iPhones, don't let other apps change their volume. There's no slider then.

You can turn all of this off with the **Other devices** setting, or just the slider with **Volume slider**.

## Where the lyrics come from

From [LRCLIB](https://lrclib.net), a free database that needs no account. Spotify doesn't let other apps use its own lyrics. The player sends LRCLIB the title, artist, album and length of the song and nothing else. If you don't want that, turn off the **Lyrics** setting.

Most lyrics there only have a time for each line. For those the player guesses when each word is sung, so the green word can be a bit off. If someone added a time for every word, it uses that.

There are often many entries for one song, and some are made for a recording that starts a bit earlier or later. The player takes the times that most entries agree on.

Not every song is in there. If there are no lyrics with times, the player looks like it always did. You can add missing ones to LRCLIB yourself.

## Good to know

- Normal Phencord plugins are `.wasm` files and can't draw covers or bars, so this one is built into `phencord.dll`.
- The DLL isn't signed, so Windows or your antivirus might complain. If you don't trust it, look at the workflow that built it or build it yourself.
- Client mods are against Discord's Terms of Service. Use at your own risk.

## Settings

| Setting | Default | What it does |
|---|---|---|
| Other devices | on | shows what plays on your phone and so on |
| Volume slider | on | changes the volume in Spotify, needs Premium and **Other devices** |
| Lyrics | on | shows the line that is sung right now and the next ones |
| Lines of lyrics | 3 | how many lines you see at once, a long one can take up two |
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
| `plugin/source/` | gets the song: `windows.rs` from this PC, `connect.rs` from other devices |
| `plugin/lyrics/` | finds the lyrics and knows which line comes when |
| `plugin/worker.rs` | background thread, asks for the song about once a second |
| `plugin/state.rs` | current song, keeps the time running in between |
| `plugin/view/` | layout: cover and title, lyrics, progress bar, buttons, volume |
| `plugin/host/` | draws what Phencord has no elements for, and notices the mouse on the volume |
| `hook.sh` | the few lines that change in Phencord itself |
| `setup/` | installer and uninstaller |

## License

MIT, same as Phencord. Not affiliated with Discord, Spotify or Phencord.
