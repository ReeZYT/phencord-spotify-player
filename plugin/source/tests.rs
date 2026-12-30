use super::*;

fn local(is_playing: bool) -> Song {
   Song {
      title: "here".to_owned(),
      is_playing,
      ..Song::default()
   }
}

fn remote(is_playing: bool, is_this_pc: bool) -> RemoteSong {
   let song = Song {
      title: "there".to_owned(),
      is_playing,
      ..Song::default()
   };
   RemoteSong { song, is_this_pc }
}

#[test]
fn other_devices_only_win_while_nothing_plays_here() {
   let title = |local, remote| choose(local, remote).1.map(|song| song.title);
   assert_eq!(title(None, None), None);
   assert_eq!(title(None, Some(remote(false, false))).as_deref(), Some("there"));
   assert_eq!(title(Some(local(false)), None).as_deref(), Some("here"));
   assert_eq!(title(Some(local(false)), Some(remote(true, false))).as_deref(), Some("there"));
   assert_eq!(title(Some(local(false)), Some(remote(false, false))).as_deref(), Some("here"));
   // Just paused here, but the web API doesn't know that yet.
   assert_eq!(title(Some(local(false)), Some(remote(true, true))).as_deref(), Some("here"));
   // Just closed here.
   assert_eq!(title(None, Some(remote(false, true))), None);
   // The media keys can be turned off in Spotify, then Windows knows nothing.
   assert_eq!(title(None, Some(remote(true, true))).as_deref(), Some("there"));
}
