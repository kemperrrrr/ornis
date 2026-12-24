//! End-to-end HUD message flow over the in-process bridge.
//!
//! A fake engine thread reacts to the page's actions and pushes text
//! updates back, exactly like the real engine does over the webview
//! transport: the test proves that data for the text travels from the
//! engine into the interface and that a button press travels back and
//! changes the rendered text.

use ornis_ui_web::{Bridge, HudModel, RichLine, ToEngine, ToUi, UiAction, UiWidget, WidgetId};

fn button(id: &str, action: &str) -> UiWidget {
    UiWidget::Button {
        id: WidgetId::new(id),
        label: RichLine::plain(id),
        action: action.to_owned(),
        enabled: true,
    }
}

#[test]
fn engine_text_updates_reach_the_hud() {
    let (ui, engine) = Bridge::pair();
    let mut hud = HudModel::default();
    engine
        .send(ToUi::Lines {
            lines: vec![RichLine::plain("Привет, ornis")],
        })
        .expect("page end alive");
    engine
        .send(ToUi::Widgets {
            widgets: vec![button("spawn", "spawn_entity")],
        })
        .expect("page end alive");
    while let Some(message) = ui.try_recv() {
        hud.apply(message);
    }
    assert_eq!(hud.lines[0].plain_text(), "Привет, ornis");
    assert_eq!(hud.widgets.len(), 1);
}

#[test]
fn button_press_round_trips_and_updates_the_text() {
    let (ui, engine) = Bridge::pair();
    let mut hud = HudModel::default();
    engine
        .send(ToUi::Widgets {
            widgets: vec![button("spawn", "spawn_entity")],
        })
        .expect("page end alive");
    while let Some(message) = ui.try_recv() {
        hud.apply(message);
    }

    // Engine thread: every spawn press increments the counter and pushes a
    // fresh status line; `quit` ends it.
    let engine_thread = std::thread::spawn(move || {
        let mut count = 0u32;
        while let Ok(action) = engine.recv() {
            match action {
                ToEngine::Pressed { action, .. } if action == "spawn_entity" => {
                    count += 1;
                    engine
                        .send(ToUi::Lines {
                            lines: vec![RichLine::plain(format!("entities: {count}"))],
                        })
                        .expect("page end alive");
                }
                ToEngine::Pressed { action, .. } if action == "quit" => break,
                _ => {}
            }
        }
    });

    let outgoing = hud
        .interact(UiAction::Pressed {
            id: "spawn".into(),
            action: "spawn_entity".into(),
        })
        .expect("button forwards an action");
    ui.send(outgoing).expect("engine end alive");
    let update = ui.recv().expect("engine answers");
    hud.apply(update);
    assert_eq!(hud.lines[0].plain_text(), "entities: 1");

    ui.send(ToEngine::Pressed {
        id: "quit".into(),
        action: "quit".into(),
    })
    .expect("engine end alive");
    engine_thread.join().expect("engine thread ends cleanly");
}
