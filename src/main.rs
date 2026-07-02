use bevy::prelude::*;

use fractal_of_everything::FractalOfEverythingPlugin;

fn main() -> AppExit {
    App::new().add_plugins(FractalOfEverythingPlugin).run()
}
