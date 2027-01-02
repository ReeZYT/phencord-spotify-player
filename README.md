# Phencord Spotify Player

A Vencord-style Spotify player for Discord Phoenix. It sits right above your name and runs as a plugin for [Phencord](https://github.com/aerosstube/phencord). A [soundboard](#soundboard), [Better CustomRPC](#better-customrpc) and [animations](#animations) are in the same download.

![The small player, open and folded](docs/small-player.png)

![The big player with the library, the home page and the song that plays](docs/big-player.png)

## Features

- **Small player:** cover, progress bar, all the buttons, volume and lyrics that run along word by word
- **Big player:** home page, library, search, queue, lyrics and podcasts. The two arrows next to the fold arrow open it
- **Playlists:** add, remove, sort and move songs, or make new playlists ([needs a sign in](#editing-playlists))
- **Any device:** shows what plays on your phone too, and moves the music between your devices
- **Without the Spotify app:** Discord can [play the music itself](#play-without-the-spotify-app)
- **Friends:** see what they listen to, and listen along
- **Your status:** the button with the eye decides whether others see what you listen to
- **Your way:** shortcuts that also work in games, a progress bar that moves with the music, English and German, the colors of your Discord theme. Click your picture in the big player for that

Most of it needs Spotify Premium, that's a limit of Spotify. Showing the song and the buttons for the Spotify app on your PC work without it.

## Installation

You need Windows x64 and the newest [Phencord](https://phencord.com/install/).

1. Download `SpotifyPlayer-Phencord.zip` from the [latest release](https://github.com/ReeZYT/phencord-spotify-player/releases/latest) and unzip it
2. Quit Discord Phoenix completely, tray icon included
3. Run `install.cmd`
4. Start Discord and turn on **SpotifyPlayer** under User Settings > Phencord Settings > Plugins

For updates just click update in Phencord like you always do. `install.cmd` changes `updates.github_repo` in Phencord's `config.json`, so they come from this repo, where a [workflow](.github/workflows/build.yml) builds every new Phencord with the plugins in it. `uninstall.cmd` gets you the original Phencord and its updates back.

## Setup

The player uses the Spotify account that you linked in Discord under User Settings > Connections. These two are optional:

### Play without the Spotify app

The music then comes from [Soloist](https://developer.spotify.com/documentation/soloist), Spotify's own player without a window. Needs Premium.

1. Create a key at [developer.spotify.com/dashboard/soloist](https://developer.spotify.com/dashboard/soloist)
2. Turn on **Play without the Spotify app** in the settings of the player and paste the key into **Soloist key** with Ctrl+V. It's like a password, so don't share it
3. Wait until the player says `Pick "Discord" as device in Spotify`. If Windows asks whether Soloist may use the network, allow it
4. Open Spotify on a phone or PC in the same network and pick **Discord** in the list of devices. You only do this once

### Editing playlists

Spotify only allows this with a small app of your own:

1. Click **Create app** in the [Spotify dashboard](https://developer.spotify.com/dashboard). Name and description don't matter
2. Enter `http://127.0.0.1:43821/callback` under **Redirect URIs**, tick **Web API** and save
3. Copy the **Client ID** into **Spotify client ID** in the settings of the player. Don't enter the client secret anywhere
4. Open the big player and click **Sign in to Spotify** at the bottom left

<img src="docs/settings.png" width="420" alt="The settings of the player">

## More plugins

They are off until you turn them on in the list of plugins, just like the player.

### Soundboard

Plays your own sounds into your microphone, without a virtual audio cable and without Krisp cutting them off. It has folders, favorites, a search and shortcuts. The button with the nine pads next to your name opens it.

Please don't abuse it. Others can only mute you as a whole, and there is no limit for the volume.

![The soundboard](docs/soundboard.png)

### Better CustomRPC

Shows others what you play. It has presets for 49 games, and you can make your own ones or save the activity of somebody else from their profile. You see a live preview before you turn it on. Games with rounds change by themselves. You choose how many rounds and how many people, and whether you stay in the lobby or it turns off after the last one. With one tick it looks like you record clips with Medal. The button with the gamepad next to your name opens it. Turn off Phencord's own CustomRPC, or others could see that one instead.

![Better CustomRPC with its presets and the live preview](docs/better-customrpc.png)

### Animations

Messages, channels, menus and popups glide in when they open. You choose how, how fast and which ones.

## Good to know

- Lyrics come from [LRCLIB](https://lrclib.net). It only gets the title, artist, album and length of the song, and you can turn that off with **Lyrics**
- Your logins stay on your PC in `%LOCALAPPDATA%\Phencord\plugin-data\spotify-player` and only go to Spotify. The Soloist key is in Phencord's `config.json` too
- The plugins are built into `phencord.dll`, because normal Phencord plugins can't draw covers or bars. The DLL isn't signed, so Windows or your antivirus might complain
- Client mods are against Discord's Terms of Service. Use at your own risk

## Build it yourself

You need Rust and git. Run `./build.sh` in Git Bash, then `install.cmd` in `dist/`. `hook.sh` has the few lines that change in Phencord itself, every plugin has its own folder: `plugin/` is the player, then `soundboard/`, `animations/` and `better-rpc/`.

## License

MIT, same as Phencord. Not affiliated with Discord, Spotify or Phencord.
