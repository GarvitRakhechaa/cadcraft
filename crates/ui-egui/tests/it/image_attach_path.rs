//! IMAGEATTACH asks for a file path at the command line, from both the menu and typed input.

use cadcraft_engine::Session;
use cadcraft_engine::cmd::file::set_image_decoder;
use cadcraft_engine::doc::{EntityKind, Raster};
use cadcraft_ui_egui::{CadApp, Services, menus};

fn images(app: &CadApp) -> usize {
    app.session.doc().map_or(0, |d| d.model.iter().filter(|e| matches!(e.kind, EntityKind::Image(_))).count())
}

#[test]
fn imageattach_asks_for_a_path_and_places_the_image() {
    set_image_decoder(|_| Raster::new(4, 2, vec![255; 32]).ok_or_else(|| "bad test raster".to_string()));
    let dir = std::env::temp_dir().join(format!("cadcraft-imageattach-path-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("test photo.png");
    std::fs::write(&file, b"pixels").unwrap();
    let services = Services {
        pick_open: Some(Box::new(|| panic!("IMAGEATTACH must not call the Open picker"))),
        start_pick: Some(Box::new(|_, _| panic!("IMAGEATTACH must not request a native dialog"))),
        ..Services::default()
    };
    let mut app = CadApp::new(Session::new(), services);

    menus::activate(&mut app, "imageattach");
    assert!(app.session.prompt_text().contains("Enter image file name"));
    app.session.cancel();
    assert_eq!(images(&app), 0);

    app.cmdline("IAT");
    assert!(app.session.prompt_text().contains("Enter image file name"));
    app.cmdline(&file.to_string_lossy());
    assert!(app.session.prompt_text().contains("Specify insertion point"));
    app.cmdline("2,3");
    app.cmdline("8");
    app.cmdline("0");
    assert!(app.session.running.is_none());
    assert_eq!(images(&app), 1);
    let _ = std::fs::remove_dir_all(&dir);
}

/// With no file system (the web) there is no name to ask for: IMAGEATTACH says what to do instead
/// of leaving a prompt that could never read the file.
#[test]
fn without_a_file_system_it_says_what_to_do() {
    let mut app = CadApp::new(Session::new(), Services { no_file_system: true, ..Services::default() });
    menus::activate(&mut app, "imageattach");
    assert!(app.session.running.is_none());
    let log = &app.session.log;
    assert!(log.iter().any(|l| l.contains("no file system")) && log.iter().any(|l| l.contains("`data`")), "{log:?}");
    // Each line fits a narrow command history.
    assert!(log.iter().filter(|l| l.contains("IMAGEATTACH") || l.contains("Attach the image")).all(|l| l.chars().count() <= 60), "{log:?}");
}
