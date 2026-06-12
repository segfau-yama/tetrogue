use bevy::input::ButtonState;
use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::*;
use std::time::Duration;

#[derive(Default)]
pub struct ControllerPlugin;

impl Plugin for ControllerPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<KeyboardInput>()
            .add_systems(Update, input_system);
    }
}

#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub struct Controller {
    pub left: Control,
    pub right: Control,
    pub soft_drop: Control,
    pub hard_drop: Control,
    pub rotate_cw: Control,
    pub rotate_ccw: Control,
    pub rotate_half: Control,
    pub hold: Control,
    pub quit: Control,
}

impl Controller {
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut Control> + '_ {
        [
            &mut self.left,
            &mut self.right,
            &mut self.soft_drop,
            &mut self.hard_drop,
            &mut self.rotate_cw,
            &mut self.rotate_ccw,
            &mut self.rotate_half,
            &mut self.hold,
            &mut self.quit,
        ]
        .into_iter()
    }
}

impl Default for Controller {
    fn default() -> Self {
        let das = Duration::from_millis(150);
        let arr = Duration::from_millis(35);
        let dcd = Duration::ZERO;

        Self {
            left: Control::new(vec![KeyCode::KeyA, KeyCode::ArrowLeft], das, arr, dcd),
            right: Control::new(vec![KeyCode::KeyD, KeyCode::ArrowRight], das, arr, dcd),
            soft_drop: Control::new(vec![KeyCode::KeyS, KeyCode::ArrowDown], das, arr, dcd),
            hard_drop: Control::new(vec![KeyCode::KeyW, KeyCode::Space], das, arr, dcd),
            rotate_cw: Control::new(vec![KeyCode::KeyK, KeyCode::ArrowUp], das, arr, dcd),
            rotate_ccw: Control::new(vec![KeyCode::KeyJ], das, arr, dcd),
            rotate_half: Control::new(vec![KeyCode::KeyL], das, arr, dcd),
            hold: Control::new(vec![KeyCode::KeyH], das, arr, dcd),
            quit: Control::new(vec![KeyCode::Escape], das, arr, dcd),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Control {
    pub preinput: bool,
    pub input: bool,
    pub keys: Vec<KeyCode>,
    pub das: Timer,
    pub arr: Timer,
    pub dcd: Timer,
}

impl Control {
    pub fn new(keys: Vec<KeyCode>, das: Duration, arr: Duration, dcd: Duration) -> Self {
        let mut dcd = Timer::new(dcd, TimerMode::Once);
        if dcd.duration().is_zero() {
            dcd.finish();
        }

        Self {
            preinput: false,
            input: false,
            keys,
            das: Timer::new(das, TimerMode::Once),
            arr: Timer::new(arr, TimerMode::Repeating),
            dcd,
        }
    }
}

impl Default for Control {
    fn default() -> Self {
        Self::new(Vec::new(), Duration::ZERO, Duration::ZERO, Duration::ZERO)
    }
}

pub fn input_system(
    mut keyboard_inputs: MessageReader<KeyboardInput>,
    time: Res<Time>,
    mut controller: ResMut<Controller>,
) {
    let delta = time.delta();
    for control in controller.iter_mut() {
        tick_control(control, delta);
    }

    for input in keyboard_inputs.read() {
        for control in controller.iter_mut() {
            if !control.keys.contains(&input.key_code) {
                continue;
            }

            match input.state {
                ButtonState::Pressed if !input.repeat => press_control(control),
                ButtonState::Released => release_control(control),
                _ => {}
            }
        }
    }
}

fn press_control(control: &mut Control) {
    control.input = true;
    control.preinput = control.dcd.is_finished();
    control.das.reset();
    control.arr.reset();
}

fn release_control(control: &mut Control) {
    control.input = false;
    control.preinput = false;
    control.das.reset();
    control.arr.reset();
    control.dcd.reset();
    if control.dcd.duration().is_zero() {
        control.dcd.finish();
    }
}

fn tick_control(control: &mut Control, delta: Duration) {
    if !control.input {
        return;
    }

    control.dcd.tick(delta);
    if control.dcd.is_finished() {
        control.preinput = true;
    }

    if control.preinput || control.das.is_finished() {
        control.arr.tick(delta);
    } else {
        control.das.tick(delta);
    }
}
