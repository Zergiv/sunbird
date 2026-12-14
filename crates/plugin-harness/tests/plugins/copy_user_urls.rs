use plugin_harness::{
   Host,
   Message,
   scenario,
};

scenario!(shows_copy_author_url_on_messages, |app| {
   let row = app.action();
   assert_eq!(row.label(), "Copy author URL");
   assert!(row.shown_on(&Message::new(900)));
});

scenario!(copies_the_author_url_from_a_message, |app| {
   let user = app.user();
   app.action().press(&Message::new(900).by(user.id()));
   assert_eq!(
      app.copied(),
      [format!("https://discord.com/users/{}", user.id())]
   );
   assert_eq!(app.toasts(), [""; 0]);
});

scenario!(phones_have_no_person_menu_row, |app| {
   if !matches!(app.host(), Host::Android | Host::Ios) {
      return;
   }
   assert_eq!(app.user_actions().len(), 0);
});

scenario!(copies_the_user_url_from_the_person_menu, |app| {
   if matches!(app.host(), Host::Android | Host::Ios) {
      return;
   }
   let rows = app.user_actions();
   let [row] = rows.as_slice() else {
      panic!("{} user menu rows", rows.len());
   };
   assert_eq!(row.label(), "Copy User URL");
   let user = app.user();
   row.press(user);
   assert_eq!(
      app.copied(),
      [format!("https://discord.com/users/{}", user.id())]
   );
   assert_eq!(app.toasts(), [""; 0]);
});
