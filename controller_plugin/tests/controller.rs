use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use controller_plugin::{Control, Controller, ControllerPlugin};
use std::time::Duration;

#[test]
fn zero_dcd_press_sets_input_and_preinput() {
    let mut app = app(Controller::default());
    send_key(&mut app, KeyCode::KeyA, ButtonState::Pressed);
    app.update();

    let controller = controller(&app);
    assert!(controller.left.input);
    assert!(controller.left.preinput);
}

#[test]
fn release_resets_input_and_timers() {
    let mut app = app(Controller::default());

    send_key(&mut app, KeyCode::KeyA, ButtonState::Pressed);
    app.update();
    send_key(&mut app, KeyCode::KeyA, ButtonState::Released);
    app.update();

    let controller = controller(&app);
    assert!(!controller.left.input);
    assert!(!controller.left.preinput);
    assert_eq!(controller.left.das.elapsed(), Duration::ZERO);
    assert_eq!(controller.left.arr.elapsed(), Duration::ZERO);
}

#[test]
fn inserted_controller_is_used() {
    let custom_controller = Controller {
        left: Control::new(
            vec![KeyCode::KeyZ],
            Duration::from_millis(100),
            Duration::from_millis(50),
            Duration::ZERO,
        ),
        ..Controller::default()
    };
    let mut app = app(custom_controller);

    send_key(&mut app, KeyCode::KeyA, ButtonState::Pressed);
    app.update();
    assert!(!controller(&app).left.input);

    send_key(&mut app, KeyCode::KeyZ, ButtonState::Pressed);
    app.update();
    assert!(controller(&app).left.input);
}

fn app(controller: Controller) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(controller)
        .add_plugins(ControllerPlugin);
    app
}

fn controller(app: &App) -> &Controller {
    app.world().resource::<Controller>()
}

fn send_key(app: &mut App, key_code: KeyCode, state: ButtonState) {
    let window = app.world_mut().spawn_empty().id();
    app.world_mut().write_message(KeyboardInput {
        key_code,
        logical_key: Key::Character("x".into()),
        state,
        text: None,
        repeat: false,
        window,
    });
}
