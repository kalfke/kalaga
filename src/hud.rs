//! In-game HUD and the title / game over / victory screens.

use bevy::prelude::*;

use crate::boss::Boss;
use crate::enemy::Enemy;
use crate::level::Level;
use crate::player::PlayerStats;
use crate::{GameState, Score};

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Title), title_screen)
            .add_systems(OnEnter(GameState::GameOver), game_over_screen)
            .add_systems(OnEnter(GameState::Victory), victory_screen)
            .add_systems(OnEnter(GameState::Playing), spawn_hud)
            .add_systems(Update, update_hud.run_if(in_state(GameState::Playing)))
            .add_systems(Update, (menu_input, blink_prompt).run_if(not(in_state(GameState::Playing))));
    }
}

#[derive(Component)]
struct ScoreText;
#[derive(Component)]
struct StatusText;
#[derive(Component)]
struct BossBar;
#[derive(Component)]
struct BossBarFill;
#[derive(Component)]
struct WarningText;
#[derive(Component)]
struct Prompt;

fn font(size: f32) -> TextFont {
    TextFont { font_size: FontSize::Px(size), ..default() }
}

fn spawn_hud(mut commands: Commands) {
    let root = commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::all(px(8)),
                ..default()
            },
            DespawnOnExit(GameState::Playing),
        ))
        .id();

    commands.entity(root).with_children(|c| {
        c.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() })
            .with_children(|c| {
                c.spawn((ScoreText, Text::new(""), font(18.0), TextColor(Color::WHITE)));
                c.spawn((
                    BossBar,
                    Node {
                        width: px(400),
                        height: px(10),
                        margin: UiRect::top(px(6)),
                        border: UiRect::all(px(1)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)),
                    BorderColor::all(Color::WHITE),
                    Visibility::Hidden,
                ))
                .with_child((
                    BossBarFill,
                    Node { width: percent(100), height: percent(100), ..default() },
                    BackgroundColor(Color::srgb(0.95, 0.25, 0.2)),
                ));
            });
        c.spawn((
            WarningText,
            Text::new("WARNING\nHEAVY BOMBER APPROACHING"),
            font(26.0),
            TextColor(Color::srgb(1.0, 0.25, 0.2)),
            TextLayout::justify(Justify::Center),
            Node { align_self: AlignSelf::Center, ..default() },
            Visibility::Hidden,
        ));
        c.spawn((StatusText, Text::new(""), font(16.0), TextColor(Color::WHITE)));
    });
}

fn update_hud(
    time: Res<Time>,
    score: Res<Score>,
    stats: Res<PlayerStats>,
    level: Res<Level>,
    boss: Query<(&Enemy, &Boss)>,
    mut texts: ParamSet<(
        Query<&mut Text, With<ScoreText>>,
        Query<&mut Text, With<StatusText>>,
    )>,
    mut bar: Query<&mut Visibility, (With<BossBar>, Without<WarningText>)>,
    mut fill: Query<&mut Node, With<BossBarFill>>,
    mut warning: Query<&mut Visibility, (With<WarningText>, Without<BossBar>)>,
) {
    if let Ok(mut t) = texts.p0().single_mut() {
        t.0 = format!("SCORE {:07}     HI {:07}", score.value, score.hi);
    }
    if let Ok(mut t) = texts.p1().single_mut() {
        t.0 = format!(
            "LIVES {}   BOMBS {}   POWER {}   {}",
            stats.lives,
            stats.bombs,
            if stats.power >= crate::player::MAX_POWER { "MAX".to_string() } else { stats.power.to_string() },
            stats.sub_label(),
        );
    }
    let boss = boss.single().ok();
    if let Ok(mut v) = bar.single_mut() {
        *v = if boss.is_some() { Visibility::Inherited } else { Visibility::Hidden };
    }
    if let (Some((enemy, b)), Ok(mut node)) = (boss, fill.single_mut()) {
        node.width = percent((enemy.hp / b.max_hp).clamp(0.0, 1.0) * 100.0);
    }
    if let Ok(mut v) = warning.single_mut() {
        let on = level.warning_active() && (time.elapsed_secs() * 3.0) as i32 % 2 == 0;
        *v = if on { Visibility::Inherited } else { Visibility::Hidden };
    }
}

fn screen(commands: &mut Commands, state: GameState, lines: &[(&str, f32, Color)], prompt: &str) {
    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: px(10),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.05, 0.45)),
            DespawnOnExit(state),
        ))
        .with_children(|c| {
            for (text, size, color) in lines {
                c.spawn((Text::new(*text), font(*size), TextColor(*color), TextLayout::justify(Justify::Center)));
            }
            c.spawn((
                Prompt,
                Text::new(prompt),
                font(20.0),
                TextColor(Color::srgb(1.0, 0.9, 0.4)),
                Node { margin: UiRect::top(px(30)), ..default() },
            ));
        });
}

fn title_screen(mut commands: Commands, score: Res<Score>) {
    let hi = format!("HI SCORE {:07}", score.hi);
    screen(
        &mut commands,
        GameState::Title,
        &[
            ("KALAGA", 64.0, Color::WHITE),
            ("OPERATION STORMFRONT", 20.0, Color::srgb(0.7, 0.85, 1.0)),
            ("", 10.0, Color::WHITE),
            (
                "ARROWS / WASD   move\nSHIFT   focus (slow, show hitbox)\nZ / SPACE   fire\nX   bomb",
                16.0,
                Color::srgb(0.85, 0.85, 0.85),
            ),
            ("", 10.0, Color::WHITE),
            (&hi, 16.0, Color::srgb(0.85, 0.85, 0.85)),
        ],
        "PRESS ENTER",
    );
}

fn game_over_screen(mut commands: Commands, score: Res<Score>) {
    let s = format!("SCORE {:07}", score.value);
    screen(
        &mut commands,
        GameState::GameOver,
        &[("GAME OVER", 52.0, Color::srgb(1.0, 0.3, 0.25)), (&s, 22.0, Color::WHITE)],
        "PRESS ENTER",
    );
}

fn victory_screen(mut commands: Commands, score: Res<Score>) {
    let s = format!("SCORE {:07}", score.value);
    let hi = format!("HI SCORE {:07}", score.hi);
    screen(
        &mut commands,
        GameState::Victory,
        &[
            ("MISSION COMPLETE", 40.0, Color::srgb(0.5, 1.0, 0.55)),
            (&s, 22.0, Color::WHITE),
            (&hi, 16.0, Color::srgb(0.85, 0.85, 0.85)),
        ],
        "PRESS ENTER",
    );
}

fn menu_input(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<GameState>>,
    mut next: ResMut<NextState<GameState>>,
) {
    if !keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
        return;
    }
    next.set(match state.get() {
        GameState::Title => GameState::Playing,
        _ => GameState::Title,
    });
}

fn blink_prompt(time: Res<Time>, mut q: Query<&mut Visibility, With<Prompt>>) {
    let on = (time.elapsed_secs() * 2.0) as i32 % 2 == 0;
    for mut v in &mut q {
        *v = if on { Visibility::Inherited } else { Visibility::Hidden };
    }
}
