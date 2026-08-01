use bevy::prelude::*;
use bevy::window::{PrimaryWindow, Window, WindowPlugin, WindowResolution};
use bevy_egui::{
    egui::{FontData, FontDefinitions, FontFamily},
    egui, EguiContexts, EguiPlugin, EguiTextureHandle, EguiUserTextures
};

const WINDOW_WIDTH: f32 = 875.0;
const WINDOW_HEIGHT: f32 = 525.0;

#[derive(Resource)]
pub struct BootStrapperStruct {
    pub progress: f32,
    pub new_version: String,
    pub message: String,
    pub uuid: String,
    pub file_size: usize
}

impl Default for BootStrapperStruct {
    fn default() -> Self {
        Self {
            progress: 25.0,
            new_version: String::from("1.0.0"),
            message: String::from("Wating for response"),
            uuid: String::from("u352Hd"),
            file_size: 50
        }
    }
}

#[derive(Resource)]
pub struct UiTextures {
    pub background: egui::TextureId,
    pub logo: egui::TextureId,
}

pub struct WindowModulePlugin;

impl Plugin for WindowModulePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "BootStrapper".into(),
                    resolution: WindowResolution::new(WINDOW_WIDTH as u32, WINDOW_HEIGHT as u32),
                    resizable: false,
                    visible: true,
                    decorations: false,
                    transparent: true,
                    ..default()
                }),
                ..default()
            }),
            EguiPlugin::default(),
        ))
        .init_resource::<BootStrapperStruct>()
        .add_systems(Startup, setup_visual_window)
        .add_systems(Update, (render_ui, setup_font));
    }
}

fn setup_visual_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut egui_user_textures: ResMut<EguiUserTextures>,
) {
    commands.spawn(Camera2d::default());

    let background_texture: Handle<Image> = asset_server.load("background_bootstrapper.png");
    let bootstrapper_logo: Handle<Image> = asset_server.load("bootstrapper_logo.png");

    let bg_id = egui_user_textures.add_image(EguiTextureHandle::Strong(background_texture));
    let logo_id = egui_user_textures.add_image(EguiTextureHandle::Strong(bootstrapper_logo));

    commands.insert_resource(UiTextures {
        background: bg_id,
        logo: logo_id,
    });
}

fn setup_font(mut contexts: EguiContexts, mut success: Local<bool>) {
    if *success {
        return;
    }

    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let mut fonts = FontDefinitions::default();

    fonts.font_data.insert(
        "bootstrapper_font".to_owned(),
        FontData::from_static(include_bytes!("../../assets/bootstrapper_font.ttf")).into(),
    );

    fonts
        .families
        .get_mut(&FontFamily::Proportional)
        .unwrap()
        .insert(0, "bootstrapper_font".to_owned());

    ctx.set_fonts(fonts);
    *success = true;
}

fn render_ui(
    mut contexts: EguiContexts,
    textures: Option<Res<UiTextures>>,
    bootstrapper: Res<BootStrapperStruct>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut frames_skipped: Local<usize>,
) {
    if *frames_skipped < 2 {
        *frames_skipped += 1;
        return;
    }

    let Ok(window) = windows.single() else { return };
    if window.physical_width() == 0 || window.physical_height() == 0 {
        return;
    }

    let Some(textures) = textures else { return };
    let Ok(ctx) = contexts.ctx_mut() else { return };

    egui::Area::new(egui::Id::new("bootstrapper_area"))
        .fixed_pos(egui::pos2(0.0, 0.0))
        .show(ctx, |ui| {
            let screen_rect = egui::Rect::from_min_size(
                egui::pos2(0.0, 0.0),
                egui::vec2(WINDOW_WIDTH, WINDOW_HEIGHT),
            );

            let painter = ui.painter();
            
            painter.image(
                textures.background,
                screen_rect,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );

            painter.rect_filled(
                screen_rect,
                0.0,
                egui::Color32::from_rgba_unmultiplied(0, 0, 0, 183),
            );

            painter.rect_filled(
                screen_rect,
                0.0,
                egui::Color32::from_rgba_unmultiplied(0, 0, 0, 120),
            );

            let logo_width = 256.0;
            let logo_height = 256.0;
            let logo_rect = egui::Rect::from_center_size(
                egui::pos2(screen_rect.center().x, screen_rect.center().y - 50.0),
                egui::vec2(logo_width, logo_height),
            );

            painter.image(
                textures.logo,
                logo_rect,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );

            draw_text_with_stroke(
                ui,
                egui::pos2(
                    screen_rect.center().x,
                    screen_rect.center().y + 120.0,
                ),
                &bootstrapper.message,
                36.0,
                egui::Color32::WHITE,
                egui::Color32::BLACK,
                3.0,
            );

            let normalized_progress = (bootstrapper.progress / 100.0).clamp(0.0, 1.0);

            ui.put(
                egui::Rect::from_center_size(
                    egui::pos2(screen_rect.center().x, screen_rect.bottom() - 80.0),
                    egui::vec2(750.0, 20.0),
                ),
                egui::ProgressBar::new(normalized_progress)
                    .corner_radius(0)
                    .desired_height(20.0)
                    .fill(egui::Color32::from_rgb(0, 120, 255))
            );

            let downloaded_mb = (normalized_progress * (bootstrapper.file_size as f32)) as u32;
            ui.put(
                egui::Rect::from_center_size(
                    egui::pos2(screen_rect.center().x, screen_rect.bottom() - 80.0),
                    egui::vec2(200.0, 20.0),
                ),
                egui::Label::new(
                    egui::RichText::new(format!("{}MB/{}MB", downloaded_mb, bootstrapper.file_size))
                        .color(egui::Color32::WHITE)
                        .size(12.0),
                ),
            );

            let version_text = format!("v{}", bootstrapper.new_version);
            let uuid_text = format!("v{}", bootstrapper.uuid);

            draw_text_with_stroke(
                ui,
                egui::Rect::from_min_size(
                    egui::pos2(4.0, screen_rect.bottom() - 50.0),
                    egui::vec2(100.0, 25.0),
                ).center(),
                &version_text,
                19.0,
                egui::Color32::WHITE,
                egui::Color32::BLACK,
                1.5,
            );

            draw_text_with_stroke(
                ui,
                egui::Rect::from_min_size(
                    egui::pos2(5.0, screen_rect.bottom() - 30.0),
                 egui::vec2(100.0, 25.0),
                ).center(),
                &uuid_text,
                19.0,
                egui::Color32::WHITE,
                egui::Color32::BLACK,
                1.5,
            );
        });
}

// utils functions
fn draw_text_with_stroke(
    ui: &mut egui::Ui,
    pos: egui::Pos2,
    text: &str,
    size: f32,
    text_color: egui::Color32,
    stroke_color: egui::Color32,
    stroke_size: f32,
) {
    let font = egui::FontId::proportional(size);
    let painter = ui.painter();

    let offsets = [
        [-1.0, 0.0],
        [1.0, 0.0],
        [0.0, -1.0],
        [0.0, 1.0],
        [-1.0, -1.0],
        [1.0, -1.0],
        [-1.0, 1.0],
        [1.0, 1.0],
    ];

    for offset in offsets {
        painter.text(
            pos + egui::vec2(
                offset[0] * stroke_size,
                offset[1] * stroke_size,
            ),
            egui::Align2::CENTER_CENTER,
            text,
            font.clone(),
            stroke_color,
        );
    }
    painter.text(
        pos,
        egui::Align2::CENTER_CENTER,
        text,
        font,
        text_color,
    );
}