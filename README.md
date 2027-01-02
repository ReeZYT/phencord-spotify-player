# Phencord Spotify Player

A Vencord-style Spotify player for Discord Phoenix. It sits right above your name and runs as a plugin for [Phencord](https://github.com/aerosstube/phencord).

![The player, open and folded](docs/open-and-folded.png)

Phencord already has SpotifyControls, but that's only three buttons in the settings and it never shows what's playing. I wanted the player I had in Vencord back.

![The whole Discord window with the player in the bottom left corner](docs/discord.png)

## Features

- Cover, title, artist, album and progress bar
- Lyrics that run along with the song, the current word is green
- Click the bar to jump to that part of the song
- Three [effects for the bar](#effects-for-the-bar), two of them move with the music
- Volume of Spotify itself, the one in Windows stays as it is. Click the speaker to mute, put the mouse on it for the slider, or turn the mouse wheel there
- Shuffle, previous, play/pause, next and repeat (green when on)
- Titles that are too long move, in the big player too. Not if animations are turned off in Windows
- A heart and a plus for the song that plays, if you are [signed in](#editing-playlists)
- Your own [shortcuts](#shortcuts), they also work while a game is in front
- Fold it with the arrow, it stays folded after a restart
- Click the cover to open Spotify
- A [big player](#playlists-and-search) with a home page, your playlists, search, queue and the whole lyrics
- See what your [friends](#friends) listen to, and listen along
- English and German
- Follows your Discord theme colors
- Also works when Spotify runs on your phone or any other device, and [moves the music](#move-the-music-to-another-device) between them
- Can play the music itself, so the Spotify app doesn't have to be open ([optional](#play-without-the-spotify-app))
- No extra login for everything else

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

## Play without the Spotify app

Discord can be a Spotify device of its own. The music then comes from [Soloist](https://developer.spotify.com/documentation/soloist), that's Spotify's own player without a window. You need Spotify Premium for that. Without it just leave it off, everything else stays the same.

1. Log in at [developer.spotify.com/dashboard/soloist](https://developer.spotify.com/dashboard/soloist) and create a key
2. In the settings of the player, turn on **Play without the Spotify app** and paste it into **Soloist key**. Click into the field and press Ctrl+V, a right click does nothing there
3. If the player says that the key looks wrong, check if it's complete. Otherwise wait until the player says `Pick "Discord" as device in Spotify`. If Windows asks whether Soloist may use the network, allow it
4. Open Spotify on your phone or PC, both in the same network, and pick **Discord** in the list of devices. You only do this once

After that you can close Spotify. Press play in Discord to go on with what you heard last, or pick a song on your phone or on [open.spotify.com](https://open.spotify.com) and choose **Discord** as the device. If something plays on your phone, the player still shows it, and you can [move it to Discord](#move-the-music-to-another-device).

The key belongs to your account, so don't share it. It's saved in Phencord's `config.json` and in `%LOCALAPPDATA%\Phencord\plugin-data\spotify-player`, together with Soloist and its login. Soloist is downloaded directly from Spotify, about once a month because old versions stop working. It ends together with Discord.

## Move the music to another device

The button with the screen and the phone, left of shuffle, shows where the music plays and all of your other devices. Click one and the music goes on there, for example from Discord to your phone and back. The button is green while it plays on another device than this PC.

- A phone is only in the list while Spotify is open on it. Open it there and it shows up after a few seconds
- Songs that you click in the big player play on that device too, until you move the music back to Discord
- **Discord** is only there with [Play without the Spotify app](#play-without-the-spotify-app)
- Spotify only allows this with Premium. The button is gone if you turn off **Other devices** in the settings

## Playlists and search

The button with the two arrows next to the fold arrow opens the big player.

![The big player with the playlists, the songs of one and the song that plays](docs/playlists.png)

With **Play without the Spotify app** the music comes from Discord, unless you [moved it](#move-the-music-to-another-device), otherwise from the device you used last. Playing needs Spotify Premium.

- **Left:** your playlists, albums, artists and podcasts. A click opens one, a double click plays all of it. Put the mouse on one and its cover becomes a button for play and pause. You can search in them and sort them, and a right click pins one to the top. The plus makes an empty playlist
- **Middle:** the [home page](#home-page), the songs of what you opened, or what the search found. A double click on a song plays it, and so does a click on the sign at its left. A click on an artist or an album opens it
- **Top:** the arrows go back and forward, the buttons at the side of your mouse do the same. The house goes back to the home page, your picture opens your [profile](#profile-look-sound-and-language), and the four corners make the player as large as Discord. A click into the empty search field shows your last searches below it
- **Right:** the song that plays with a large cover, the playlist it comes from and the next song, its lyrics, the queue with what you heard before, your friends, or where the music comes from and how good it is. The buttons at the bottom right switch between them. A click on a line of the lyrics jumps there, and the two arrows above them show them large in the middle
- Drag the gaps between the three parts to make the left or the right one wider. The player remembers that
- One click marks a song. Ctrl adds more to it, Shift takes all in between, and Ctrl+A is for all of them. The menu and the six dots at the left of a song are for all marked ones then
- A right click on any playlist, album, artist or podcast opens its menu: play it, put it into the queue, save or follow it, copy the link. An opened album also has a heart for that. Saving needs you to be [signed in](#editing-playlists)
- The page of an artist has albums, singles and what they appear on in parts of their own. Spotify doesn't tell apps anymore which songs of an artist are the most popular, so the songs are the ones its search finds first
- If a shuffled playlist is **Liked Songs**, the player uses a link for it that Spotify never told anybody about. If that doesn't work for your account, it sends up to 300 of your liked songs instead
- Podcasts go on where you stopped, and you see how much of an episode is left
- Above the songs of a playlist you can search in it and sort it, a click on the name of a column does that too. Another click on the same one turns it around. It then plays in that order too, but only the next 300 songs. Long playlists need a moment first, because all of their songs have to be loaded for that
- The three dots or a right click on a song open its menu: add it to a playlist or the queue, go to its radio, the artist or the album, copy the link
- The radio of a song has up to 50 songs that fit to it. Spotify doesn't let apps see its own ones, so these are the songs that it recommends for this one, and another time they are different
- Put the mouse on the bar of the song to see the time you would jump to
- In a playlist the shuffle button has a third state with a star: after every three songs it plays one that isn't in the playlist but fits to it
- In a small window the left side only shows the covers, and the right side takes the place of the songs

While it's open it gets all the keys:

| Key | What it does |
|---|---|
| Space | play or pause |
| Left, right | jump 5 seconds, or move the chosen bar |
| M | mute |
| Tab, Shift+Tab | go through everything, Enter or Space clicks it |
| Up, down | stay in the same list |
| Ctrl+A, C, X, V | in the search field |
| Ctrl+K, Ctrl+F | search everywhere, or in this playlist |
| Ctrl+A | mark all songs |
| Ctrl+N | new playlist |
| Ctrl+S, Ctrl+R | shuffle, repeat |
| Ctrl+left, right | previous or next song |
| Ctrl+up, down | volume |
| Alt+left, right | back and forward |
| Alt+Shift+B | like the song that plays |
| Alt+Shift+H, S, 0 | home page, Liked Songs, your library |
| Alt+Shift+1, 2, 3, 4 | your playlists, podcasts, artists, albums |
| Alt+Shift+J, Q, L | the song that plays, queue, lyrics |
| F11 | as large as Discord |
| Esc | closes the menu or the last searches, then the window |

Most of them are the ones of the Spotify app, your profile lists them too.

Spotify doesn't let other apps reorder the queue, change crossfade, Automix and the equalizer, or show Canvas and videos. You can only do that in the Spotify app.

This also goes through the Spotify account you linked in Discord. What you type into the search is only sent to Spotify.

The last 30 things you searched for are saved in `%LOCALAPPDATA%\Phencord\plugin-data\spotify-player\search-history.json` and stay on this PC. Spotify doesn't tell other apps what you searched for on your phone. It does tell what you played there, so that's in the same place below your searches.

### Home page

Spotify keeps its own home page to itself, so the player makes one out of what it's allowed to see:

- your playlists, the ones you played last come first
- Daily Mix and the like, if Spotify's search finds them
- songs that fit to what you listen to
- what you played recently, new releases of your artists
- your top artists and songs of the last month, only if you are [signed in](#editing-playlists)

Parts that are empty aren't shown. It's loaded again every ten minutes.

### Shortcuts

Click your picture at the top right and choose keys for play or pause, the next and previous song, louder and quieter. None of them are set at first. They work everywhere in Windows, also while another program or a game is in front.

- Letters and numbers need Ctrl or Alt with them, the F keys work alone. F12 belongs to Windows
- Windows gives the keys only to the player then, so take ones that you don't need anywhere else. On many keyboards Ctrl+Alt is the same as AltGr, so Ctrl+Alt+Q can be the one for @
- If another program already has the same keys, the list says so
- Some games don't let any other program have shortcuts while you play

### Profile, look, sound and language

Click your picture at the top right. You can change the language there, normally it's the one of Windows. Words like Artist and Playlist stay English.

#### Effects for the bar

**Bar of the song** in your profile changes it in both players:

- **Normal** is a straight line
- **Wave** is a line that moves in waves, like in Android. It gets flat when you pause
- **Pulse** is a line with soft hills that rise with the music. The bass is in the middle, and it gets higher to both sides
- **Spectrum** shows colorful bars, low sounds on the left and high ones on the right

For Pulse and Spectrum the player listens to what Spotify plays on this PC. Windows gives it the sound of Spotify alone, so games and calls are not part of it. It's only used for the bar and never saved or sent anywhere. If the music plays on your phone, or if Windows doesn't let the player listen, the bar moves by itself and doesn't fit the music exactly.

The effects need a bit more power than the normal bar, because Discord has to draw it about 30 times per second. They stop when you pause, fold the small player or minimize Discord. If animations are turned off in Windows they don't move at all.

If [Discord plays the music itself](#play-without-the-spotify-app), there are two settings for the sound. The music stops for a moment when you change them:

- **Loudness** makes all songs equally loud, or turns that off
- **Exclusive mode** sends the sound to your device without Windows changing it. Everything else is silent while music plays, Discord calls too

You also see the quality, but Spotify picks that one itself.

### Friends

The button with the two people shows what your Discord friends play on Spotify, and what they played before. This comes from their Discord status, so they need to have Spotify linked and visible there. If the list says that it doesn't know your friends yet, restart Discord once.

The headphones next to a friend play the same song at the same position, and the next ones too. If the friend pauses, your music pauses too. It ends when you pick your own music or click the headphones again. Everybody hears it from their own account, so you need Spotify Premium.

This isn't a real Jam. Only the Spotify app can start one, there's a button for that below your friends.

## Editing playlists

Spotify doesn't let Discord change your playlists or see the artists you follow, so this needs a small app of your own at Spotify. It takes two minutes:

1. Open the [Spotify dashboard](https://developer.spotify.com/dashboard), sign in and click **Create app**. Name and description don't matter
2. Enter `http://127.0.0.1:43821/callback` under **Redirect URIs**, tick **Web API** and save
3. Copy the **Client ID** into **Spotify client ID** in the settings of the player. You don't need the client secret, so don't enter it anywhere
4. Open the big player, click **Sign in to Spotify** at the bottom left and say yes in the browser

Now every song has a plus, the one that plays has a heart for your liked songs, you can save albums, you see and follow artists and podcasts, and your top artists and songs on the home page. The plus is a green check mark if the song is in one of your playlists already. It opens the same window as in Spotify: check the playlists the song should be in, uncheck the others and click **Done**. **New playlist** makes a private one with this song. It's named like the song, or like what you typed into the search field above it. If a song is in a playlist twice, unchecking removes both.

Your own playlists have three dots next to the play button, a right click on them at the left does the same. You can rename and delete them there. The name turns into a text field then, a click on the name does the same: Enter or a click somewhere else saves it, Escape keeps the old one. Spotify keeps a deleted playlist for 90 days, you can bring it back in your Spotify account under [Recover playlists](https://support.spotify.com/article/save-recover-playlists/).

**Edit cover and description** in the same menu also changes who can see it. The cover can be any picture on your PC, the player cuts out its middle.

To move a song in one of them, put the mouse on it and drag the six dots at its left. Drop it on another playlist on the left to add it there. The mouse wheel scrolls while you hold it, and Escape lets it go. For long ways its menu has **Move to the top** and **Move to the end**. The songs only move while they are in the order of the playlist, so not while they are sorted.

The heart and the plus are in the small player too, right of the title. They aren't there while it's folded.

To know where the check marks go, the player reads the songs of your own playlists. With thousands of songs that takes a while the first time, because Spotify only answers a few requests. It remembers them in `playlist-songs.json` next to the login, goes on there after a restart, and later only reads the playlists that have changed. Signing out deletes that file.

The login is saved in `%LOCALAPPDATA%\Phencord\plugin-data\spotify-player\login.json` and only goes to Spotify. To sign out, click **Sign out** in your profile. You can also remove the app in your [Spotify account](https://www.spotify.com/account/apps/).

If you signed in with an older version, everything still works, but the top artists and songs, following artists, going on in a podcast and changing covers need you to sign in again.

## Where the song comes from

If Discord plays the music itself, the player gets everything directly from Soloist.

If the Spotify app is playing on your PC, the player reads the same media session Windows uses for its volume flyout. That's instant and needs no internet.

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

<img src="docs/settings.png" width="420" alt="The settings of the player">

| Setting | Default | What it does |
|---|---|---|
| Other devices | on | shows what plays on your phone and so on |
| Volume slider | on | changes the volume in Spotify, needs Premium and **Other devices** |
| Play without the Spotify app | off | Discord becomes a Spotify device, needs Premium and a key |
| Soloist key | empty | the key for that, see [above](#play-without-the-spotify-app) |
| Spotify client ID | empty | only for changing playlists and seeing your artists, see [above](#editing-playlists) |
| Lyrics | on | shows the line that is sung right now and the next ones |
| Lines of lyrics | 3 | how many lines you see at once, a long one can take up two |
| Show the album | on | third line below the artist |
| Hide while paused | off | player disappears until the music plays again |

## More extensions

The download has three more plugins in it. All of them are off until you turn them on under User Settings > Phencord Settings > Plugins.

**Soundboard** plays your own sounds into your microphone, without a virtual audio cable and without Krisp cutting them off. It has folders, favorites, a search and shortcuts, and opens with the button with the nine pads next to your name. MP3, WAV, OGG, FLAC and M4A work.

Please don't abuse it. Others can't mute it like Discord's soundboard, only you as a whole, and there is no limit for the volume.

**Animations** makes Discord move. Messages, channels, members and friends glide in one after another when you open a chat or a server. New messages, right click menus, popups and the pages of the settings do that too. You can choose between smooth, bouncy and only fading, make it faster or slower, and turn off the parts that you don't want.

Things only move when they open. When something closes, Discord takes it away at once, so there's nothing left to move. If animations are turned off in Windows, they are off here too.

**BetterCustomRPC** shows others what you play. It has presets for 49 games with pictures, like Roblox, Counter-Strike 2, League of Legends and Minecraft, and you can save your own ones. The games stay as they are, **Edit a copy** makes one of them yours so that you can change everything in it. With the tick for Medal, any of them looks like you record clips of it. Games that show more than their name, like PUBG or League of Legends, change by themselves while they're live: lobby, match, map and score, one match after the other. In Roblox and Minecraft you choose what you play in it, others see the new one right away and the timer goes on. In your own presets you can write several texts into a line with `|` between them, they take turns. The menu behind the dots on an activity, in the profile of a person, can save it as a preset. The gear in the list of plugins opens everything, and so does the button with the gamepad next to your name.

The preview on the right looks like your profile in Discord, with the timer and the buttons. Nobody else sees it until you click on **Activate**, and then they see exactly what it has reached. The timer counts from that click and never jumps, only games like PUBG and League of Legends start it again with every match, like the real ones. What is live stays live after a restart, the timer starts again then.

The games use their own application at Discord, so that voice channels show their name and icon as well. For everything that Discord doesn't know it needs the ID of an application from the [Discord developer portal](https://discord.com/developers/applications), enter it at the top. Voice channels show the name that you gave it there. If you have used Phencord's own CustomRPC before, it takes the ID from there. Turn that one off, or others could see it instead. The pictures of the games come from Discord, and the one of Medal from Apple's App Store. Your PC loads them from there for the preview.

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
| `plugin/soloist/` | plays without the Spotify app: downloads, starts and controls Soloist |
| `plugin/library/` | your playlists, the search and the home page for the big player |
| `plugin/account/` | the login that is needed to change playlists |
| `plugin/keyboard/` | the keys in the big player |
| `plugin/shortcuts.rs` | the keys that work everywhere |
| `plugin/language/` | the German texts |
| `plugin/friends.rs` | what your friends listen to |
| `plugin/together.rs` | listening along with one of them |
| `plugin/preferences.rs` | what you chose in your profile |
| `plugin/popup.rs` | where the menus and the window for playlists open |
| `plugin/scroll.rs` | how far its lists are scrolled |
| `plugin/dragging.rs` | moves a song of a playlist with the mouse |
| `plugin/fields.rs` | the text fields of the big player |
| `plugin/lyrics/` | finds the lyrics and knows which line comes when |
| `plugin/worker.rs` | background thread, asks for the song about once a second |
| `plugin/ticker.rs` | redraws the lyrics for every word |
| `plugin/effects/` | moves the bar of the song, and listens to the music for that |
| `plugin/marquee.rs` | moves the title of the song if it is too long |
| `plugin/files.rs` | where Soloist and the logins are saved |
| `plugin/state.rs` | current song, keeps the time running in between |
| `plugin/view/` | layout: cover and title, lyrics, progress bar, buttons, volume |
| `plugin/host/` | draws what Phencord has no elements for, and notices the mouse on the volume |
| `soundboard/plugin/` | the soundboard: your sounds, the window and the shortcuts |
| `soundboard/mixer/` | the library that adds the sounds to your voice |
| `animations/plugin/` | the animations: `places.rs` finds what moves, `motion.rs` says how |
| `better-rpc/plugin/` | Better CustomRPC: `games.rs` has the presets, `view/preview.rs` is the preview |
| `hook.sh` | the few lines that change in Phencord itself |
| `setup/` | installer and uninstaller |

## License

MIT, same as Phencord. Not affiliated with Discord, Spotify or Phencord.
