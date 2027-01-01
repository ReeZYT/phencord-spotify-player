use super::{
   super::{
      test_rt,
      tests::{
         drop_box_vec,
         make_mouse_event,
      },
      vec::read_vec,
   },
   *,
};
use crate::ui_tap::alloc::test_hooks;

const PROPAGATE: usize = 0x20;
const SLIDER: Target = Target {
   plugin: 3,
   key:    9,
   // 10 wide
   size:   0.5,
   is_vertical: false,
   end:    None,
};
const BOX: Target = Target {
   plugin: 3,
   key:    11,
   size:   0.0,
   is_vertical: false,
   end:    None,
};

/// What is held and hovered is global.
fn alone() -> MutexGuard<'static, ()> {
   static ALONE: Mutex<()> = Mutex::new(());
   lock(&ALONE)
}

/// Calls a listener of a slider that goes from x = 100 to x = 160. Returns
/// whether others get the event as well.
fn call(listener: Listener, target: Target, button: MouseButton, x: f32) -> bool {
   let mut hitbox = [0_u8; 0x30];
   for (i, side) in [100.0_f32, 0.0, 60.0, 20.0].iter().enumerate() {
      hitbox[8 + i * 4..][..4].copy_from_slice(&side.to_ne_bytes());
   }
   let mut event = make_mouse_event(1, button, false, false, false, false);
   event[..4].copy_from_slice(&x.to_ne_bytes());
   let (mut window, mut app) = (0_u8, [1_u8; 0x40]);
   // SAFETY: everything lives for the call and is as large as what Discord
   // passes, as far as it is read.
   unsafe {
      listener(
         &raw const target,
         event.as_ptr().cast(),
         DispatchPhase::Bubble as u8,
         hitbox.as_ptr().cast(),
         (&raw mut window).cast(),
         app.as_mut_ptr().cast(),
      );
   }
   app[PROPAGATE] == 1
}

#[test]
fn follows_the_mouse_until_the_button_goes_up() {
   let _alone = alone();
   let rt = test_rt::Guard::install(true, Some(PROPAGATE), true);
   let left = MouseButton::Left;
   let told = || {
      let actions = rt.take_dispatched().into_iter();
      actions.map(|(_, action)| action.arg).collect::<Vec<_>>()
   };

   call(on_move, SLIDER, left, 125.0);
   assert!(call(on_down, SLIDER, MouseButton::Right, 120.0));
   assert!(told().is_empty(), "nobody holds it");

   assert!(!call(on_down, SLIDER, left, 125.0));
   // Now the mouse doesn't have to be on it anymore.
   rt.set_hovered(false);
   call(on_move, SLIDER, left, 125.1);
   call(on_move, Target { key: 8, ..SLIDER }, left, 145.0);
   call(on_move, SLIDER, left, 145.0);
   call(on_move, SLIDER, left, 900.0);
   call(on_move, SLIDER, left, 3.0);
   assert_eq!(told(), [40, 80, 100, 0]);

   call(on_up, SLIDER, left, 3.0);
   call(on_move, SLIDER, left, 125.0);
   assert!(call(on_down, SLIDER, left, 125.0), "something covers it");
   assert!(told().is_empty());
}

#[test]
fn says_when_it_was_let_go() {
   let _alone = alone();
   let rt = test_rt::Guard::install(true, Some(PROPAGATE), true);
   let left = MouseButton::Left;
   let handle = Target {
      end: Some(12),
      ..SLIDER
   };
   call(on_up, handle, left, 125.0);
   call(on_down, handle, left, 125.0);
   call(on_up, handle, left, 125.0);
   call(on_up, handle, left, 125.0);
   let actions = rt.take_dispatched().into_iter();
   let told: Vec<_> = actions.map(|(_, action)| (action.key, action.arg)).collect();
   assert_eq!(told, [(9, 40), (12, 1)]);
}

#[test]
fn notices_when_the_mouse_comes_and_goes() {
   let _alone = alone();
   let rt = test_rt::Guard::install(true, Some(PROPAGATE), true);
   let left = MouseButton::Left;
   let told = || {
      let actions = rt.take_dispatched().into_iter();
      actions
         .map(|(_, action)| (action.key, action.arg))
         .collect::<Vec<_>>()
   };
   call(on_hover, BOX, left, 90.0);
   assert!(told().is_empty());
   call(on_hover, BOX, left, 101.0);
   call(on_hover, BOX, left, 102.0);
   assert_eq!(told(), [(11, 1)]);

   // Stays while dragging.
   call(on_down, SLIDER, left, 130.0);
   call(on_hover, BOX, left, 300.0);
   call(on_exit, BOX, left, 300.0);
   assert_eq!(told(), [(9, 50)]);
   call(on_up, SLIDER, left, 300.0);
   call(on_hover, BOX, left, 300.0);
   assert_eq!(told(), [(11, 0)]);

   call(on_hover, BOX, left, 101.0);
   call(on_exit, BOX, left, 101.0);
   assert_eq!(told(), [(11, 1), (11, 0)]);
}

#[test]
fn discord_can_free_the_listeners() {
   let guard = test_hooks::Guard::install();
   let mut inter = [0_u8; 0x240];
   let inter = inter.as_mut_ptr();
   // SAFETY: at 0x198 is an empty vector.
   unsafe {
      attach(inter, None, &MOVE, SLIDER);
      assert_eq!(guard.stats(), (0, 0, 0, 0));
      attach(inter, Some(0x198), &MOVE, SLIDER);
      let (_, listeners, count) = read_vec(inter.add(0x198)).unwrap();
      let [data, _] = listeners.read_unaligned();
      assert!(count == 1 && *(data as *const Target) == SLIDER);
      drop_box_vec(inter.add(0x198));
   }
   let (allocs, deallocs, live, mismatches) = guard.stats();
   assert_eq!((allocs, live, mismatches), (deallocs, 0, 0));
}

#[test]
fn a_scrollbar_goes_from_top_to_bottom() {
   let bar = Target {
      size: 0.25,
      is_vertical: true,
      ..SLIDER
   };
   // 200 high, so the knob has a way of 150.
   let at = |y| position([0.0, y], [10.0, 100.0, 6.0, 200.0], bar);
   assert_eq!([at(0.0), at(125.0), at(200.0), at(275.0), at(900.0)], [0, 0, 5_000, 10_000, 10_000]);
}

#[test]
fn notices_that_the_mouse_is_gone() {
   assert!(is_close(Some([10, 10]), Some([12, 9])));
   assert!(!is_close(Some([10, 10]), Some([10, 60])));
   assert!(is_close(None, Some([10, 10])), "without an answer it counts as there");
}
