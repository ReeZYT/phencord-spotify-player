//! The German texts. Words that German Spotify users also say in English, like
//! artist or playlist, stay as they are.

pub(super) fn german(text: &str) -> Option<&'static str> {
   Some(match text {
      // The small player.
      "Playlists and search" => "Playlists und Suche",
      "Show the whole player" => "Ganzen Player anzeigen",
      "Fold the player" => "Player einklappen",
      "Play" => "Abspielen",
      "Pause" => "Pause",
      "Previous" => "Zurück",
      "Next" => "Weiter",
      "Shuffle is off" => "Shuffle ist aus",
      "Shuffle is on" => "Shuffle ist an",
      "Shuffle with suggestions is on" => "Shuffle mit Vorschlägen ist an",
      "Repeat is off" => "Wiederholen ist aus",
      "Repeats everything" => "Wiederholt alles",
      "Repeats this song" => "Wiederholt diesen Song",
      "Play on another device" => "Auf anderem Gerät abspielen",
      "Plays on {}" => "Läuft auf {}",
      "Mute ({}%)" => "Stummschalten ({} %)",
      "Unmute" => "Ton an",
      // Shown there while nothing is playing.
      "Add your key in the settings" => "Trag deinen Schlüssel ein",
      "The key in the settings looks wrong" => "Der Schlüssel stimmt nicht",
      "Getting the player from Spotify" => "Player wird geladen",
      "Starting" => "Startet",
      "Pick \"Discord\" as device in Spotify" => "Wähl in Spotify „Discord“ als Gerät",
      "Nothing is playing" => "Es läuft nichts",
      "Didn't work, see phencord.log" => "Ging nicht, siehe phencord.log",

      // The top of the big player.
      "Search songs, artists, albums and playlists" => "Songs, Artists, Alben und Playlists suchen",
      "Home" => "Startseite",
      "Close" => "Schließen",
      "Clear" => "Leeren",

      // The library.
      "Your Library" => "Bibliothek",
      "Liked Songs" => "Lieblingssongs",
      "All" => "Alles",
      "Albums" => "Alben",
      "No albums" => "Keine Alben",
      "Albums you save in Spotify show up here" => "Hier stehen Alben, die du in Spotify speicherst",
      "No artists" => "Keine Artists",
      "Artists you follow in Spotify show up here" => "Hier stehen Artists, denen du in Spotify folgst",
      "No playlists" => "Keine Playlists",
      "Playlists you make in Spotify show up here" => "Hier stehen Playlists, die du in Spotify erstellst",
      "The client ID looks wrong" => "Die Client-ID stimmt nicht",
      "Sign in to Spotify" => "Bei Spotify anmelden",
      "Sign in again to see more" => "Neu anmelden für mehr",
      "Waiting for your browser" => "Warte auf deinen Browser",
      "That didn't work, try again" => "Ging nicht, nochmal versuchen",

      // What the browser says after signing in.
      "Done! You can close this and go back to Discord." => "Fertig! Du kannst das hier schließen und zurück zu Discord.",
      "Spotify didn't give the permission. Go back to Discord to try it again." => {
         "Spotify hat die Erlaubnis nicht gegeben. Versuch es in Discord nochmal."
      },

      // Songs and search results.
      "Title" => "Titel",
      "1 song" => "1 Song",
      "{} songs" => "{} Songs",
      "Show more" => "Mehr anzeigen",
      "There are no songs in it" => "Hier sind keine Songs drin",
      "Search for a song and add it with the plus" => "Such einen Song und füg ihn mit dem Plus hinzu",
      "Nothing found" => "Nichts gefunden",
      "Try other words or another filter" => "Versuch andere Wörter oder einen anderen Filter",
      "Recent searches" => "Letzte Suchen",
      "Clear recent searches" => "Suchverlauf löschen",
      "Nothing here yet. What you search for in this player shows up here" => {
         "Noch nichts da. Was du in diesem Player suchst, steht dann hier"
      },
      "Recently played on all your devices" => "Zuletzt gehört auf allen Geräten",
      "Search" => "Suche",

      // The home page.
      "Welcome back" => "Willkommen zurück",
      "Welcome back, {}" => "Willkommen zurück, {}",
      "Made for you" => "Für dich gemacht",
      "Songs you could like" => "Songs, die dir gefallen könnten",
      "Recently played" => "Zuletzt gehört",
      "Your top artists this month" => "Deine Top-Artists diesen Monat",
      "Your top songs this month" => "Deine Top-Songs diesen Monat",
      "New from your artists" => "Neu von deinen Artists",
      "Show all" => "Alle anzeigen",
      "Show less" => "Weniger anzeigen",
      "Nothing here yet" => "Hier ist noch nichts",
      "Listen to some music, or sign in on the left" => "Hör ein bisschen Musik oder melde dich links an",

      // Your profile.
      "Profile" => "Profil",
      "Your Spotify account" => "Dein Spotify-Konto",
      "Look" => "Aussehen",
      "Bar of the song" => "Songbalken",
      "Pulse and Spectrum move with the music that plays on this PC" => {
         "Puls und Spektrum bewegen sich zur Musik, die auf diesem PC läuft"
      },
      "Wave" => "Welle",
      "Pulse" => "Puls",
      "Spectrum" => "Spektrum",
      "Sound" => "Klang",
      "Quality" => "Qualität",
      "Low" => "Niedrig",
      "High" => "Hoch",
      "Very high" => "Sehr hoch",
      "Lossless" => "Verlustfrei",
      "Spotify picks it, other apps can't change it" => "Wählt Spotify selbst, andere Apps können sie nicht ändern",
      "Loudness" => "Lautheit",
      "Makes all songs equally loud" => "Macht alle Songs gleich laut",
      "Off" => "Aus",
      "On" => "An",
      "Quiet" => "Leise",
      "Normal" => "Normal",
      "Loud" => "Laut",
      "Exclusive mode" => "Exklusiver Modus",
      "Sends the sound to your device unchanged. You can't hear anything else meanwhile" => {
         "Gibt den Ton unverändert an dein Gerät. Alles andere ist solange stumm, auch Discord"
      },
      "These need \"Play without the Spotify app\" in the settings" => {
         "Dafür muss „Play without the Spotify app“ in den Einstellungen an sein"
      },
      "The music stops for a moment when you change this" => "Beim Ändern setzt die Musik kurz aus",
      "Language" => "Sprache",
      "Automatic" => "Automatisch",
      "Account" => "Konto",
      "Open your profile in Spotify" => "Profil in Spotify öffnen",
      "Sign out" => "Abmelden",

      // The right side.
      "Nothing" => "Nichts",
      "No lyrics yet" => "Noch kein Songtext",
      "Still looking for them" => "Er wird noch gesucht",
      "Nobody has added them for this song, or they are turned off in the settings" => {
         "Für diesen Song hat ihn niemand eingetragen, oder er ist in den Einstellungen aus"
      },
      "Now playing" => "Läuft gerade",
      "Lyrics" => "Songtext",
      "Queue" => "Warteschlange",
      "Friends" => "Freunde",
      "Sound and device" => "Klang und Gerät",
      "Pick a song to start" => "Such dir einen Song aus",
      "No lyrics" => "Kein Songtext",
      "Next in queue" => "Als Nächstes in der Warteschlange",
      "Next up" => "Als Nächstes",
      "Similar songs after that" => "Danach ähnliche Songs",
      "Right now" => "Gerade",
      "Plays on" => "Läuft auf",
      "Another device" => "Ein anderes Gerät",
      "Spotify on this PC" => "Spotify auf diesem PC",
      "Discord on this PC" => "Discord auf diesem PC",
      "Only known while Discord plays" => "Nur bekannt, wenn Discord spielt",
      "Volume" => "Lautstärke",
      "On, with suggestions" => "An, mit Vorschlägen",
      "Repeat" => "Wiederholen",
      "Everything" => "Alles",
      "This song" => "Diesen Song",
      "Not possible here" => "Geht hier nicht",
      "Crossfade and Automix" => "Crossfade und Automix",
      "Turn them on in the Spotify app. Other apps can't change them" => {
         "Schalte sie in der Spotify-App ein. Andere Apps können sie nicht ändern"
      },
      "Spotify plays the sound itself, so nobody else can change it" => {
         "Den Ton spielt Spotify selbst ab, deshalb kann ihn niemand sonst ändern"
      },
      "Play in a voice channel" => "Im Sprachkanal abspielen",
      "Only you can hear it. Spotify doesn't allow playing it for others" => {
         "Nur du hörst es. Spotify erlaubt nicht, es für andere abzuspielen"
      },
      "Canvas and videos" => "Canvas und Videos",
      "Spotify only shows them in its own apps" => "Zeigt Spotify nur in den eigenen Apps",

      // Friends.
      "Nobody is listening" => "Gerade hört niemand",
      "Discord friends show up here when they play something on Spotify" => {
         "Hier stehen Freunde aus Discord, sobald sie etwas auf Spotify hören"
      },
      "Restart Discord once, then your friends show up here" => {
         "Starte Discord einmal neu, dann stehen hier deine Freunde"
      },
      "Listening along with {}" => "Du hörst mit {} mit",
      "Not listening along anymore" => "Du hörst nicht mehr mit",
      "now" => "jetzt",
      "{} min" => "{} Min.",
      "{} h" => "{} Std.",
      "The headphones play the same song at the same position, and go on with every new one. Needs Premium" => {
         "Der Kopfhörer spielt denselben Song an derselben Stelle und macht bei jedem neuen mit. Braucht Premium"
      },
      "Only the Spotify app can start a real Jam" => "Eine echte Jam kann nur die Spotify-App starten",
      "Open Spotify" => "Spotify öffnen",

      // The menu of a song, and the window that asks for playlists.
      "Add to playlist" => "Zu Playlist hinzufügen",
      "Remove from Liked Songs" => "Aus Lieblingssongs entfernen",
      "Save to Liked Songs" => "Zu Lieblingssongs",
      "Remove from this playlist" => "Aus dieser Playlist entfernen",
      "Add to queue" => "In die Warteschlange",
      "Go to artist" => "Zum Artist",
      "Go to album" => "Zum Album",
      "Copy song link" => "Songlink kopieren",
      "Needs a client ID, see README" => "Braucht eine Client-ID, siehe README",
      "Sign in on the left first" => "Melde dich erst links an",
      "Still reading your songs" => "Deine Songs werden noch gelesen",
      "Only for songs" => "Nur für Songs",
      "Saved in" => "Gespeichert in",
      "Your playlists" => "Deine Playlists",
      "No playlist found" => "Keine Playlist gefunden",
      "You can make a new one" => "Du kannst eine neue erstellen",
      "Find a playlist" => "Playlist suchen",
      "New playlist" => "Neue Playlist",
      "New playlist \"{}\"" => "Neue Playlist „{}“",
      "Loading" => "Lädt",
      "Cancel" => "Abbrechen",
      "Done" => "Fertig",

      // Your devices.
      "Looking for your devices" => "Suche deine Geräte",
      "Playing on" => "Läuft gerade auf",
      "Move the music to" => "Woanders abspielen",
      "Moving the music" => "Wird verbunden",
      "On this PC" => "Auf diesem PC",
      "Only works in the Spotify app" => "Geht nur in der Spotify-App",
      "Phone missing? Open Spotify there, then it shows up here" => {
         "Handy fehlt? Öffne dort Spotify, dann taucht es hier auf"
      },
      "It can't be reached. Open Spotify there and try again" => {
         "Nicht erreichbar. Öffne dort Spotify und versuch es nochmal"
      },

      // What a click did, and why something didn't work.
      "Link copied" => "Link kopiert",
      "Couldn't copy the link" => "Link konnte nicht kopiert werden",
      "Added to queue" => "Zur Warteschlange hinzugefügt",
      "Added to {}" => "Zu {} hinzugefügt",
      "Removed from {}" => "Aus {} entfernt",
      "Changes saved" => "Änderungen gespeichert",
      "That didn't work" => "Das hat nicht geklappt",
      "Try again" => "Nochmal versuchen",
      "Spotify doesn't let you change this" => "Spotify lässt dich das nicht ändern",
      "Sign in to Spotify again to change playlists" => "Melde dich neu bei Spotify an, um Playlists zu ändern",
      "Spotify only shows Discord the playlists on your profile" => {
         "Spotify zeigt Discord nur die Playlists auf deinem Profil"
      },
      "No access to Spotify. Link it to Discord under User Settings > Connections" => {
         "Kein Zugriff auf Spotify. Verknüpf es in Discord unter Einstellungen > Verknüpfungen"
      },
      "Spotify doesn't let Discord see this. It works after signing in" => {
         "Spotify zeigt Discord das nicht. Nach dem Anmelden klappt es"
      },
      "Spotify only allows this with Premium" => "Spotify erlaubt das nur mit Premium",
      "Spotify can't find this" => "Spotify findet das nicht",
      "Too many requests, try again in a minute" => "Zu viele Anfragen, versuch es in einer Minute nochmal",
      "Spotify didn't answer, try again" => "Spotify antwortet nicht, versuch es nochmal",
      "Nothing to play on. Open Spotify somewhere, or turn on \"Play without the Spotify app\"" => {
         "Kein Gerät zum Abspielen. Öffne Spotify irgendwo oder schalte „Play without the Spotify app“ ein"
      },
      "You can only reorder and remove songs in the Spotify app, it doesn't let other apps do that" => {
         "Umsortieren und Entfernen geht nur in der Spotify-App, andere Apps lässt sie das nicht"
      },
      _ => return None,
   })
}
