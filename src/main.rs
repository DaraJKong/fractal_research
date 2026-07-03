use bevy::prelude::*;

use fractal_research::FractalResearchPlugin;

fn main() -> AppExit {
    App::new().add_plugins(FractalResearchPlugin).run()
}
