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
      "Others see what you listen to" => "Andere sehen, was du hörst",
      "Nobody sees what you listen to" => "Niemand sieht, was du hörst",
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
      "No podcasts" => "Keine Podcasts",
      "Podcasts you follow in Spotify show up here" => "Hier stehen Podcasts, denen du in Spotify folgst",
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

      // The buttons of an opened album, artist or podcast.
      "Follow" => "Folgen",
      "Following" => "Folge ich",
      "Saved {}" => "{} gespeichert",
      "{} isn't saved anymore" => "{} ist nicht mehr gespeichert",
      "You follow {} now" => "Du folgst jetzt {}",
      "You don't follow {} anymore" => "Du folgst {} nicht mehr",
      "Sign in again on the left first" => "Melde dich erst links neu an",
      "{} episodes" => "{} Folgen",
      "Played" => "Gehört",
      "{} min left" => "noch {} Min.",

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
      "Show what you listen to" => "Zeigen, was du hörst",
      "Others see it in your Discord status, no matter which device plays it" => {
         "Andere sehen es in deinem Discord-Status, egal auf welchem Gerät es läuft"
      },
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
      "Shortcuts" => "Tastenkürzel",
      "They work everywhere, also while a game is in front. Other programs don't get these keys anymore" => {
         "Sie gehen überall, auch wenn ein Spiel vorne ist. Andere Programme bekommen diese Tasten dann nicht mehr"
      },
      "Play or pause" => "Abspielen oder Pause",
      "Next song" => "Nächster Song",
      "Previous song" => "Vorheriger Song",
      "Louder" => "Lauter",
      "Quieter" => "Leiser",
      "Choose keys" => "Tasten wählen",
      "Press the keys" => "Drück die Tasten",
      "Remove" => "Entfernen",
      "Esc cancels, Del removes it" => "Esc bricht ab, Entf löscht es",
      "Another program already uses these keys" => "Ein anderes Programm benutzt diese Tasten schon",
      "This key doesn't work, try another one" => "Diese Taste geht nicht, nimm eine andere",
      "Hold Ctrl or Alt as well, or take one of the F keys" => "Halte Strg oder Alt dazu oder nimm eine F-Taste",
      "Ctrl" => "Strg",
      "Shift" => "Umschalt",
      "Space" => "Leertaste",
      "Page up" => "Bild auf",
      "Page down" => "Bild ab",
      "End" => "Ende",
      "Home key" => "Pos 1",
      "Insert" => "Einfg",
      "Del" => "Entf",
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
      "Crossfade and Automix" => "Crossfade und Automix",
      "Turn them on in the Spotify app. Other apps can't change them" => {
         "Schalte sie in der Spotify-App ein. Andere Apps können sie nicht ändern"
      },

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

      // Searching and sorting in a playlist, and its menu.
      "Search in this playlist" => "In Playlist suchen",
      "No song in this playlist has these words" => "Kein Song in dieser Playlist passt dazu",
      "Loading the other songs" => "Die anderen Songs werden geladen",
      "Playlist order" => "Reihenfolge der Playlist",
      "Recently added" => "Zuletzt hinzugefügt",
      "Rename" => "Umbenennen",
      "Name of the playlist" => "Name der Playlist",
      "Delete" => "Löschen",
      "Delete playlist" => "Playlist löschen",
      "Delete \"{}\"?" => "„{}“ löschen?",
      "You can bring it back on spotify.com for 90 days" => "Auf spotify.com kannst du sie 90 Tage lang wiederherstellen",
      "It's called {} now" => "Heißt jetzt {}",
      "Playlist deleted" => "Playlist gelöscht",
      "Move to the top" => "Ganz nach oben",
      "Move to the end" => "Ganz nach unten",
      "Somebody has changed this playlist, try it again" => "Die Playlist wurde woanders geändert, versuch's nochmal",

      // The menu of a song, and the window that asks for playlists.
      "Add to playlist" => "Zu Playlist hinzufügen",
      "Remove from Liked Songs" => "Aus Lieblingssongs entfernen",
      "Save to Liked Songs" => "Zu Lieblingssongs",
      "Remove from this playlist" => "Aus Playlist entfernen",
      "Add to queue" => "In die Warteschlange",
      "Go to song radio" => "Zum Song-Radio",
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
      // The library and everything in its menus.
      "Search in your library" => "In Bibliothek suchen",
      "Order from Spotify" => "Reihenfolge von Spotify",
      "Name" => "Name",
      "Creator" => "Von",
      "Save to your library" => "In Bibliothek speichern",
      "Remove from your library" => "Aus Bibliothek entfernen",
      "Stop following" => "Nicht mehr folgen",
      "Pin to the top" => "Oben anpinnen",
      "Unpin" => "Nicht mehr anpinnen",
      "Copy link" => "Link kopieren",
      "My playlist no. {}" => "Meine Playlist Nr. {}",
      "Already in {}" => "Schon in {}",
      "{} songs marked" => "{} Songs markiert",
      "{} songs added to queue" => "{} Songs zur Warteschlange hinzugefügt",
      "Drop it on one of your playlists on the left" => "Zieh ihn links auf eine deiner Playlists",
      "Drop the {} songs on one of your playlists on the left" => "Zieh die {} Songs links auf eine deiner Playlists",
      "Click on the name to change it" => "Klick auf den Namen, um ihn zu ändern",

      // The window that changes a playlist.
      "Edit cover and description" => "Details bearbeiten",
      "Edit playlist" => "Playlist bearbeiten",
      "Describe your playlist" => "Beschreib deine Playlist",
      "Private" => "Privat",
      "Public" => "Öffentlich",
      "Private playlist" => "Private Playlist",
      "Public playlist" => "Öffentliche Playlist",
      "Choose a cover" => "Cover auswählen",
      "Choose a picture" => "Bild auswählen",
      "Save" => "Speichern",
      "Playlist changed" => "Playlist geändert",
      "Cover changed, Spotify sometimes needs a minute for it" => {
         "Cover geändert, Spotify braucht dafür manchmal eine Minute"
      },
      "This picture can't be used, try another one" => "Dieses Bild geht nicht, nimm ein anderes",
      "Sign out and in again in your profile, then you can change covers" => {
         "Melde dich in deinem Profil ab und neu an, dann kannst du Cover ändern"
      },

      // Songs, artists and what the search finds.
      "Album" => "Album",
      "Added" => "Hinzugefügt",
      "Length" => "Länge",
      "Today" => "Heute",
      "Yesterday" => "Gestern",
      "{} days ago" => "Vor {} Tagen",
      "{} hr" => "{} Std.",
      "about {}" => "etwa {}",
      "Singles and EPs" => "Singles und EPs",
      "Appears on" => "Zu hören auf",
      "Show more songs" => "Mehr Songs anzeigen",
      "Show fewer songs" => "Weniger Songs anzeigen",
      "Top result" => "Top-Ergebnis",
      "Song" => "Song",
      "Loading more" => "Lädt mehr",

      // Everywhere in the big player.
      "Back" => "Zurück",
      "Forward" => "Vor",
      "Fullscreen" => "Vollbild",
      "Leave fullscreen" => "Vollbild verlassen",
      "Large lyrics" => "Großer Songtext",
      "Plays from" => "Läuft aus",

      // The keys that always work there.
      "Shortcuts in this window" => "Tastenkürzel in diesem Fenster",
      "Mark all songs" => "Alle Songs markieren",
      "Shuffle" => "Shuffle",
      "Previous or next song" => "Voriger oder nächster Song",
      "Back and forward" => "Zurück und vor",
      "Like the song that plays" => "Aktuellen Song liken",
      "Home, Liked Songs, library" => "Startseite, Lieblingssongs, Bibliothek",
      "Playlists, podcasts, artists, albums" => "Playlists, Podcasts, Artists, Alben",
      "Now playing, queue, lyrics" => "Läuft gerade, Warteschlange, Songtext",
      _ => return None,
   })
}
