#![windows_subsystem = "windows"]

use raylib::ffi::{self, GuiSetFont};
use raylib::ffi::GuiSetStyle;
use raylib::prelude::*;
use raylib::consts::KeyboardKey;

const WINDOW_WIDTH: i32 = 1000;
const WINDOW_HEIGHT: i32 = 800;
const DEFAULT_FPS: i32 = 60;

// macro_rules! vector2 {
//     ($x:expr, $y:expr) => {
//         Vector2 {
//             x: $x as f32,
//             y: $y as f32,
//         }
//     };
// }

fn _load_texture_from_bytes(rl: &mut RaylibHandle, thread: &RaylibThread, bytes: &[u8], file_ext: &str) -> Texture2D {
    let image = Image::load_image_from_mem(file_ext, bytes)
        .expect("Failed!");
    rl.load_texture_from_image(thread, &image)
        .expect("Failed!")
}
fn _load_sound_from_bytes<'a>(audio: &'a RaylibAudio, bytes: &[u8], file_ext: &str) -> Sound<'a> {
    let wave = audio.new_wave_from_memory(file_ext, bytes)
        .expect("Failed");
    audio.new_sound_from_wave(&wave)
        .expect("Failed!")
}
fn _load_music_from_bytes<'a>(audio: &'a RaylibAudio, bytes: &[u8], file_ext: &str) -> Music<'a> {
    audio.new_music_from_memory(file_ext, &bytes.to_vec())
        .expect("Failed!")
}
fn _load_font_from_bytes<'a>(rl: &mut RaylibHandle, thread: &RaylibThread, bytes: &[u8], file_ext: &str, font_size: i32) -> Font {
    rl.load_font_from_memory(thread, file_ext, bytes, font_size, None)
        .expect("Failed!")
}

pub struct Assets<'a> {
    pub background: Texture2D,
    pub player: Texture2D,
    pub snowball_gun: Texture2D,
    pub snowball: Texture2D,
    pub gingerbread_man: Texture2D,
    pub coin: Texture2D,
    pub key: Texture2D,
    pub title_screen: Texture2D,
    pub pause_play_button_sprite_sheet: Texture2D,
    pub click: Sound<'a>,
    pub collect: Sound<'a>,
    pub fail: Sound<'a>,
    pub hit: Sound<'a>,
    pub kaching: Sound<'a>,
    pub throw: Sound<'a>,
    pub background_music: Music<'a>,
    pub font: Font,
}

impl<'a> Assets<'a>{
    pub fn load(rl: &mut RaylibHandle, thread: &RaylibThread, audio: &'a RaylibAudio) -> Self {
        Self {
            background: rl.load_texture(thread, "D:\\Sharaths folder\\Rust Projects\\snowball-fight\\target\\release\\Textures\\background.png").unwrap(),
            player: rl.load_texture(thread, "D:\\Sharaths folder\\Rust Projects\\snowball-fight\\target\\release\\Textures\\santa.png").unwrap(),
            snowball_gun: rl.load_texture(thread, "D:\\Sharaths folder\\Rust Projects\\snowball-fight\\target\\release\\Textures\\snowball_gun.png").unwrap(),
            snowball: rl.load_texture(thread, "D:\\Sharaths folder\\Rust Projects\\snowball-fight\\target\\release\\Textures\\snowball.png").unwrap(),
            gingerbread_man: rl.load_texture(thread, "D:\\Sharaths folder\\Rust Projects\\snowball-fight\\target\\release\\Textures\\gingerbread_man.png").unwrap(),
            coin: rl.load_texture(thread, "D:\\Sharaths folder\\Rust Projects\\snowball-fight\\target\\release\\Textures\\coin.png").unwrap(),
            key: rl.load_texture(thread, "D:\\Sharaths folder\\Rust Projects\\snowball-fight\\target\\release\\Textures\\key.png").unwrap(),
            title_screen: rl.load_texture(thread, "D:\\Sharaths folder\\Rust Projects\\snowball-fight\\target\\release\\Textures\\title_screen.png").unwrap(),
            pause_play_button_sprite_sheet: rl.load_texture(thread, "D:\\Sharaths folder\\Rust Projects\\snowball-fight\\target\\release\\Textures\\pause_play_button_sprite_sheet.png").unwrap(),
            font: rl.load_font_ex(thread, "D:\\Sharaths folder\\Rust Projects\\snowball-fight\\target\\release\\Fonts\\font.ttf", 64, None).unwrap(),
            click: audio.new_sound("D:\\Sharaths folder\\Rust Projects\\snowball-fight\\target\\release\\Sounds\\click.wav").unwrap(),
            collect: audio.new_sound("D:\\Sharaths folder\\Rust Projects\\snowball-fight\\target\\release\\Sounds\\collect.wav").unwrap(),
            fail: audio.new_sound("D:\\Sharaths folder\\Rust Projects\\snowball-fight\\target\\release\\Sounds\\fail.wav").unwrap(),
            hit: audio.new_sound("D:\\Sharaths folder\\Rust Projects\\snowball-fight\\target\\release\\Sounds\\hit.wav").unwrap(),
            kaching: audio.new_sound("D:\\Sharaths folder\\Rust Projects\\snowball-fight\\target\\release\\Sounds\\kaching.wav").unwrap(),
            throw: audio.new_sound("D:\\Sharaths folder\\Rust Projects\\snowball-fight\\target\\release\\Sounds\\throw.wav").unwrap(),
            background_music: audio.new_music("D:\\Sharaths folder\\Rust Projects\\snowball-fight\\target\\release\\Sounds\\background_music.wav").unwrap(),
        }
    }
}

struct Player {
    position: Vector2,
    size: Vector2, 
    velocity_x: f32,
    velocity_y: f32,
    shooting_power: f32,
    health: f32,
    pointer_angle: f32,
    coins: i32,
    keys: i32,
    should_shoot: bool,
    is_deflecting: bool,
    deflection_update_time: f32,
    is_haste: bool,
    haste_update_time: f32,
    snowball_gun: SnowballGun,
}

impl Player {
    const GROUND_Y: i32 = WINDOW_HEIGHT - 100;
    const MAX_SHOOTING_POWER: f32 = 100.0;
    const MAX_HEALTH: f32 = 100.0;
    const JUMP_STRENGTH: f32 = -12.0;
    const GRAVITY: f32 = 0.5;
    const POWERUP_DURATION: f32 = 20.0;

    fn new(assets: &Assets, snowball_gun: SnowballGun) -> Self{
        Self {
            size: Vector2::new(assets.player.width as f32, assets.player.height as f32),
            position: Vector2::new(WINDOW_WIDTH as f32 / 2.0, Self::GROUND_Y as f32 - assets.player.height as f32),
            velocity_x: 8.0,
            velocity_y: 0.0,
            shooting_power: 0.0,
            pointer_angle: 0.0,
            coins: 0,
            keys: 0,
            health: Self::MAX_HEALTH,
            should_shoot: false,
            is_deflecting: false,
            deflection_update_time: 0.0,
            is_haste: false,
            haste_update_time: 0.0,
            snowball_gun,
        }
    }

    fn draw(&self, d: &mut RaylibDrawHandle, assets: &Assets) {
        let src = Rectangle::new(0.0, 0.0, if self.pointer_angle > -90.0 && self.pointer_angle < 90.0 {-self.size.x} else {self.size.x}, self.size.y);
        let dest = Rectangle::new(self.position.x, self.position.y, self.size.x, self.size.y);
        d.draw_texture_pro(&assets.player, src, dest, Vector2::new(0.0, 0.0), 0.0, Color::WHITE);
        self.snowball_gun.draw(d, assets);
    }
    
    fn update(&mut self, rl: &mut RaylibHandle, time_elapsed: f32) {
        if rl.is_key_down(KeyboardKey::KEY_A) && self.position.x > 0.0 {
            self.position.x -= self.velocity_x;
        }
        if rl.is_key_down(KeyboardKey::KEY_D) && self.position.x + self.size.x < WINDOW_WIDTH as f32 {
            self.position.x += self.velocity_x;
        }
        if rl.is_key_down(KeyboardKey::KEY_SPACE) {
            self.shooting_power += if self.is_haste {200.0} else {100.0} * rl.get_frame_time();
            // self.shooting_power = self.shooting_power.clamp(0.0, Self::MAX_SHOOTING_POWER);
            if self.shooting_power >= Self::MAX_SHOOTING_POWER {
                self.shooting_power = Self::MAX_SHOOTING_POWER;
            }
        }
        if rl.is_key_released(KeyboardKey::KEY_SPACE) {
            self.should_shoot = true;
        }
        if rl.is_key_pressed(KeyboardKey::KEY_W) && self.position.y + self.size.y >= Self::GROUND_Y as f32 {
            self.velocity_y = Self::JUMP_STRENGTH;
        }
        if self.is_deflecting {
            if time_elapsed - self.deflection_update_time >= Self::POWERUP_DURATION {
                self.is_deflecting = false;
            }
        }
        if self.is_haste {
            if time_elapsed - self.haste_update_time >= Self::POWERUP_DURATION {
                self.is_haste = false;
            }
        }
        
        self.position.y += self.velocity_y;
        if self.position.y + self.size.y > Self::GROUND_Y as f32 {
            self.velocity_y = 0.0;
            self.position.y = Self::GROUND_Y as f32 - self.size.y;
        }
        self.velocity_y += Self::GRAVITY;

        let follow_position = Vector2::new(self.position.x + self.size.x / 2.0, self.position.y + self.size.y / 2.0);
        let mouse_pos = rl.get_mouse_position();
        let delta = mouse_pos - follow_position;
        self.pointer_angle = delta.y.atan2(delta.x) * RAD2DEG as f32;

        self.snowball_gun.update(rl, follow_position, self.pointer_angle);
        println!("Dt: {}", rl.get_frame_time());
    }
}

struct SnowballGun {
    position: Vector2, 
    size: Vector2,
    src: Rectangle,
    origin: Vector2,
    angle_deg: f32,
}

impl SnowballGun {
    fn new(follow_position: Vector2, assets: &Assets) -> Self {
        let size = Vector2::new(assets.snowball_gun.width as f32, assets.snowball_gun.height as f32);
        Self {
            position: follow_position,
            size,
            src: Rectangle::new(0.0, 0.0, size.x, size.y),
            origin: Vector2::new(size.x / 2.0, size.y / 2.0),
            angle_deg: 0.0,
        }
    }

    fn draw(&self, d: &mut RaylibDrawHandle, assets: &Assets) {
        let dest = Rectangle::new(self.position.x, self.position.y, self.size.x, self.size.y);
        d.draw_texture_pro(&assets.snowball_gun, self.src, dest, self.origin, self.angle_deg, Color::WHITE);
        d.draw_circle_v(self.position, 3.0, Color::BLACK);
    }

    fn update(&mut self, _rl: &mut RaylibHandle, follow_position: Vector2, angle_deg: f32) {
        self.position = follow_position;
        self.angle_deg = angle_deg;
        if self.angle_deg < -90.0 || self.angle_deg > 90.0 {
            self.src = Rectangle::new(0.0, 0.0, self.size.x, -self.size.y);
        } else {
            self.src = Rectangle::new(0.0, 0.0, self.size.x, self.size.y);
        }
        // println!("Angle Deg: {}", angle_deg);
    }
}

struct Snowball {
    position: Vector2,
    size: Vector2,
    velocity: Vector2,
    shot_power: f32,
    destruction_update_time: f32,
    is_on_ground: bool,
    should_be_destroyed: bool,
    created_destruction_timer: bool,
    is_player_snowball: bool,
}

impl Snowball {
    const GRAVITY: f32 = 1000.0;
    const DRAG: f32 = 0.99;
    const GROUND_Y: i32 = Player::GROUND_Y;

    fn new(center: Vector2, angle_direction: f32, shot_power: f32, assets: &Assets, is_player_snowball: bool) -> Self {
        let angle_rad = angle_direction * DEG2RAD as f32;
        let fire_power = 1000.0 * shot_power / 100.0;
        let size = Vector2::new(assets.snowball.width as f32, assets.snowball.height as f32);
        let position = center - size / 2.0;
        Self {
            position,
            size,
            velocity: Vector2::new(angle_rad.cos() * fire_power, angle_rad.sin() * fire_power),
            shot_power,
            destruction_update_time: 0.0,
            is_on_ground: false,
            should_be_destroyed: false,
            created_destruction_timer: false,
            is_player_snowball,
        }
    }
    fn draw(&self, d: &mut RaylibDrawHandle, assets: &Assets) {
        d.draw_texture_v(&assets.snowball, self.position, Color::WHITE);
    }
    fn update(&mut self, rl: &mut RaylibHandle, time_elapsed: f32) {
        self.velocity.y += Self::GRAVITY * rl.get_frame_time();
        self.velocity *= Self::DRAG;
        self.position += self.velocity * rl.get_frame_time();

        if self.position.y + self.size.y >= Self::GROUND_Y as f32 {
            self.is_on_ground = true;
            self.position.y = Self::GROUND_Y as f32 - self.size.y;
            self.velocity.y *= -0.4;
            if self.velocity.y.abs() < 50.0 {
                self.velocity.y = 0.0;
            }
        }
        if self.is_on_ground && !self.created_destruction_timer {
            self.destruction_update_time = time_elapsed;
            self.created_destruction_timer = true;
        }
        if self.created_destruction_timer {
            if time_elapsed - self.destruction_update_time > 4.0 {
                self.should_be_destroyed = true;
            }
        }
    }
}

struct GingerbreadMan {
    position: Vector2,
    size: Vector2,
    center: Vector2,
    velocity: f32,
    shooting_cooldown: f32,
    health: f32,
    distance_moved: f32,
    shooting_update_time: f32,
    angle_deg: f32,
    should_shoot: bool,
    should_be_destroyed: bool,
    has_reached_position: bool,
    is_left_of_player: bool,
    is_special: bool,
    snowball_gun: SnowballGun,
}

impl GingerbreadMan {
    const MAX_HEALTH: f32 = 20.0;
    const SPECIAL_MAX_HEALTH: f32 = 40.0;
    const DISTANCE_TO_MOVE: f32 = 300.0;

    fn new(position: Vector2, assets: &Assets, snowball_gun: SnowballGun, rl: &RaylibHandle, is_special: bool) -> Self {
        let size = Vector2::new(assets.gingerbread_man.width as f32, assets.gingerbread_man.height as f32);
        Self {
            position,
            size,
            center: position + size / 2.0,
            velocity: 7.0 * DEFAULT_FPS as f32,
            shooting_cooldown: rl.get_random_value::<i32>(15..20) as f32 / 10.0,
            health: if is_special {Self::SPECIAL_MAX_HEALTH} else {Self::MAX_HEALTH},
            distance_moved: 0.0,
            shooting_update_time: 0.0,
            angle_deg: 0.0,
            should_shoot: false,
            should_be_destroyed: false,
            has_reached_position: false,
            is_left_of_player: false,
            is_special,
            snowball_gun,
        }
    }

    fn draw(&self, d: &mut RaylibDrawHandle, assets: &Assets) {
        d.draw_texture(&assets.gingerbread_man, self.position.x as i32, self.position.y as i32, if self.is_special {Color::GOLD} else {Color::WHITE});
        let text = format!("{}", self.health as i32);
        let text_slice = text.as_str();
        d.draw_text_ex(&assets.font, text_slice, Vector2::new(self.position.x + 50.0, self.position.y - 40.0), 30.0, 1.0, Color::BLACK);
        self.snowball_gun.draw(d, assets);
    }

    fn update(&mut self, rl: &mut RaylibHandle, time_elapsed: f32, player_center: Vector2) {
        if self.center.x < WINDOW_WIDTH as f32 / 2.0 {
            self.is_left_of_player = true;
        } else {
            self.is_left_of_player = false;
        }

        if self.has_reached_position {
            if time_elapsed - self.shooting_update_time >= self.shooting_cooldown {
                self.should_shoot = true;
                self.shooting_update_time = time_elapsed;
            }
            if self.is_left_of_player && player_center.x - self.center.x - 100.0 < 100.0 {
                self.position.x -= self.velocity * rl.get_frame_time();
            }
            if !self.is_left_of_player && self.center.x - 100.0 - player_center.x < 100.0 {
                self.position.x += self.velocity * rl.get_frame_time();
            }
            if self.is_left_of_player && player_center.x - self.center.x > 700.0 {
                self.position.x += self.velocity * rl.get_frame_time();
            }
            if !self.is_left_of_player && self.center.x - player_center.x > 700.0 {
                self.position.x -= self.velocity * rl.get_frame_time();
            }
        } else {
            if self.is_left_of_player {
                self.position.x += self.velocity * rl.get_frame_time();
            } else {
                self.position.x -= self.velocity * rl.get_frame_time();
            }

            self.distance_moved += self.velocity * rl.get_frame_time();

            if self.distance_moved >= Self::DISTANCE_TO_MOVE {
                self.has_reached_position = true;
            }
        }
        if self.health <= 0.0 {
            self.should_be_destroyed = true;
        }
        self.center = self.position + self.size / 2.0;
        let delta = player_center - self.center;
        self.angle_deg = delta.y.atan2(delta.x) * RAD2DEG as f32;
        self.snowball_gun.update(rl, self.center, self.angle_deg);
    }
}

struct Coin {
    position: Vector2,
    size: Vector2,
    velocity_y: f32,
    should_be_destroyed: bool,
}

impl Coin {
    const MAX_VELOCITY: f32 = 0.5;

    fn new(position: Vector2, assets: &Assets) -> Self {
        Self {
            position,
            size: Vector2::new(assets.coin.width as f32, assets.coin.height as f32),
            velocity_y: 0.0,
            should_be_destroyed: false,
        }
    }

    fn draw(&self, d: &mut RaylibDrawHandle, assets: &Assets) {
        d.draw_texture(&assets.coin, self.position.x as i32, self.position.y as i32, Color::WHITE);
    }
    fn update(&mut self, _rl: &mut RaylibHandle, time_elasped: f32) {
        self.velocity_y = time_elasped.sin() * Self::MAX_VELOCITY;
        self.position.y += self.velocity_y;
    }
}
struct Key {
    position: Vector2,
    size: Vector2,
    velocity_y: f32,
    should_be_destroyed: bool,
}

impl Key {
    const MAX_VELOCITY: f32 = 0.5;

    fn new(position: Vector2, assets: &Assets) -> Self {
        Self {
            position,
            size: Vector2::new(assets.key.width as f32, assets.key.height as f32),
            velocity_y: 0.0,
            should_be_destroyed: false,
        }
    }

    fn draw(&self, d: &mut RaylibDrawHandle, assets: &Assets) {
        d.draw_texture(&assets.key, self.position.x as i32, self.position.y as i32, Color::WHITE);
    }
    fn update(&mut self, _rl: &mut RaylibHandle, time_elasped: f32) {
        self.velocity_y = time_elasped.sin() * Self::MAX_VELOCITY;
        self.position.y += self.velocity_y;
    }
}

struct Game<'a> {
    assets: Assets<'a>,
    player: Player,
    snowballs: Vec<Snowball>,
    gingerbread_men: Vec<GingerbreadMan>,
    coins: Vec<Coin>,
    keys: Vec<Key>,
    is_in_title_screen: bool,
    is_paused: bool,
    special_gingerbread_man_counter: i32,
    time_elapsed: f32,
}

impl<'a> Game<'a> {
    const SPAWN_POSITIONS: [Vector2; 2] = [Vector2::new(-100.0,Player::GROUND_Y as f32 - 280.0), Vector2::new(WINDOW_WIDTH as f32 + 100.0, Player::GROUND_Y as f32 - 280.0)];
    const START_BUTTON_BOUNDS: Rectangle = Rectangle::new(365.0, 530.0, 260.0, 110.0);
    const PAUSE_PLAY_BUTTON_BOUNDS: Rectangle = Rectangle::new(50.0, WINDOW_HEIGHT as f32 - 100.0, 50.0, 50.0);

    fn new(assets: Assets<'a>) -> Self {
        unsafe {
            GuiSetFont(*assets.font);
            GuiSetStyle(ffi::GuiControl::DEFAULT as i32, ffi::GuiDefaultProperty::TEXT_SIZE as i32, 30);
            GuiSetStyle(ffi::GuiControl::BUTTON as i32, ffi::GuiControlProperty::BASE_COLOR_NORMAL as i32, Color::new(52, 152, 219, 255).color_to_int());
            GuiSetStyle(ffi::GuiControl::BUTTON as i32, ffi::GuiControlProperty::BASE_COLOR_FOCUSED as i32, Color::new(52, 152, 219, 255).color_to_int());
            GuiSetStyle(ffi::GuiControl::BUTTON as i32, ffi::GuiControlProperty::BASE_COLOR_PRESSED as i32, Color::new(24, 44, 97, 255).color_to_int());
            GuiSetStyle(ffi::GuiControl::BUTTON as i32, ffi::GuiControlProperty::BASE_COLOR_DISABLED as i32, Color::LIGHTSKYBLUE.color_to_int());
            
            GuiSetStyle(ffi::GuiControl::BUTTON as i32, ffi::GuiControlProperty::BORDER_COLOR_NORMAL as i32, Color::BLACK.color_to_int());
            GuiSetStyle(ffi::GuiControl::BUTTON as i32, ffi::GuiControlProperty::BORDER_COLOR_FOCUSED as i32, Color::BLACK.color_to_int());
            GuiSetStyle(ffi::GuiControl::BUTTON as i32, ffi::GuiControlProperty::BORDER_COLOR_PRESSED as i32, Color::BLACK.color_to_int());
            GuiSetStyle(ffi::GuiControl::BUTTON as i32, ffi::GuiControlProperty::BORDER_COLOR_DISABLED as i32, Color::DARKSLATEGRAY.color_to_int());
            
            GuiSetStyle(ffi::GuiControl::BUTTON as i32, ffi::GuiControlProperty::TEXT_COLOR_NORMAL as i32, Color::BLACK.color_to_int());
            GuiSetStyle(ffi::GuiControl::BUTTON as i32, ffi::GuiControlProperty::TEXT_COLOR_FOCUSED as i32, Color::BLACK.color_to_int());
            GuiSetStyle(ffi::GuiControl::BUTTON as i32, ffi::GuiControlProperty::TEXT_COLOR_PRESSED as i32, Color::WHITE.color_to_int());
            GuiSetStyle(ffi::GuiControl::BUTTON as i32, ffi::GuiControlProperty::TEXT_COLOR_DISABLED as i32, Color::GRAY.color_to_int());
            GuiSetStyle(ffi::GuiControl::BUTTON as i32, ffi::GuiControlProperty::TEXT_ALIGNMENT as i32, ffi::GuiTextAlignment::TEXT_ALIGN_LEFT as i32);
        }

        assets.background_music.play_stream();
        let player_snowball_gun: SnowballGun = SnowballGun::new(Vector2::new(0.0, 0.0), &assets);
        let player = Player::new(&assets, player_snowball_gun);
        Self {
            assets,
            player,
            snowballs: vec![],
            gingerbread_men: vec![],
            coins: vec![],
            keys: vec![],
            is_in_title_screen: true,
            is_paused: false,
            special_gingerbread_man_counter: 0,
            time_elapsed: 0.0,
        }
    }

    fn draw(&mut self, d: &mut RaylibDrawHandle) {
        let mut src: Rectangle;
        let mut dest: Rectangle;

        if self.is_in_title_screen {
            d.draw_texture(&self.assets.title_screen, 0, 0, Color::WHITE);
        } else {
            d.draw_texture(&self.assets.background, 0, 0, Color::WHITE);
            for gingerbread_man in &self.gingerbread_men {
                gingerbread_man.draw(d, &self.assets);
            }
            self.player.draw(d, &self.assets);
            for snowball in &self.snowballs {
                snowball.draw(d, &self.assets);
            }
            for coin in &self.coins {
                coin.draw(d, &self.assets);
            }
            for key in &self.keys {
                key.draw(d, &self.assets);
            }
            d.draw_rectangle_v(Vector2::new(40.0, 40.0), Vector2::new(250.0, 50.0), Color::GRAY);
            let mut level_meter: i32 = (self.player.health / Player::MAX_HEALTH * 250.0) as i32;
            d.draw_rectangle_gradient_v(40, 40, level_meter, 50, Color::RED, Color::DARKRED);
            d.draw_rectangle_lines_ex(Rectangle::new(40.0, 40.0, 250.0, 50.0), 2.0, Color::BLACK);
            let mut text: String = format!("Health: {}", self.player.health as i32);
            let mut text_slice: &str = text.as_str();
            d.draw_text_ex(&self.assets.font, text_slice, Vector2::new(50.0, 50.0), 35.0, 1.0, Color::BLACK);
    
            d.draw_rectangle_v(Vector2::new(40.0, 120.0), Vector2::new(250.0, 50.0), Color::GRAY);
            level_meter = (self.player.shooting_power / Player::MAX_SHOOTING_POWER * 250.0) as i32;
            d.draw_rectangle_gradient_v(40, 120, level_meter, 50, Color::BLUE, Color::DARKBLUE);
            d.draw_rectangle_lines_ex(Rectangle::new(40.0, 120.0, 250.0, 50.0), 2.0, Color::BLACK);
            d.draw_text_ex(&self.assets.font, "Shot Power", Vector2::new(50.0, 130.0), 35.0, 1.0, Color::BLACK);
            
            if self.player.is_deflecting {
                d.draw_rectangle_v(Vector2::new(50.0, 400.0), Vector2::new(200.0, 40.0), Color::GRAY);
                level_meter = 200 - ((self.time_elapsed - self.player.deflection_update_time) / Player::POWERUP_DURATION * 200.0) as i32;
                d.draw_rectangle_gradient_v(50, 400, level_meter, 40, Color::GOLD, Color::GOLDENROD);
                d.draw_rectangle_lines_ex(Rectangle::new(50.0, 400.0, 200.0, 40.0), 2.0, Color::BLACK);
                d.draw_text_ex(&self.assets.font, "Deflecting", Vector2::new(60.0, 405.0), 30.0, 1.0, Color::BLACK);
            }
            if self.player.is_haste {
                d.draw_rectangle_v(Vector2::new(50.0, 480.0), Vector2::new(200.0, 40.0), Color::GRAY);
                level_meter = 200 - ((self.time_elapsed - self.player.haste_update_time) / Player::POWERUP_DURATION * 200.0) as i32;
                d.draw_rectangle_gradient_v(50, 480, level_meter, 40, Color::GREEN, Color::DARKGREEN);
                d.draw_rectangle_lines_ex(Rectangle::new(50.0, 480.0, 200.0, 40.0), 2.0, Color::BLACK);
                d.draw_text_ex(&self.assets.font, "Haste", Vector2::new(60.0, 485.0), 30.0, 1.0, Color::BLACK);
            }
    
            if self.player.keys < 2 {
                unsafe {
                    ffi::GuiDisable();
                }
            }
    
            if unsafe{ffi::GuiButton(ffi::Rectangle{x: WINDOW_WIDTH as f32 - 300.0, y: 120.0, width: 200.0, height: 60.0}, b"Purchase\0".as_ptr() as *const i8)} == 1 {
                self.player.is_deflecting = true;
                self.player.deflection_update_time = self.time_elapsed;
                self.player.keys -= 2;
                self.assets.kaching.play();
            }
            src = Rectangle::new(0.0, 0.0, 75.0, 75.0);
            dest = Rectangle::new(WINDOW_WIDTH as f32 - 155.0, 125.0, 50.0, 50.0);
            d.draw_texture_pro(&self.assets.key, src, dest, Vector2::zero(), 0.0, Color::WHITE);
    
            unsafe {
                ffi::GuiEnable();
            }

            if self.player.coins < 10 {
                unsafe {
                    ffi::GuiDisable();
                }
            }
    
            if unsafe{ffi::GuiButton(ffi::Rectangle{x: WINDOW_WIDTH as f32 - 300.0, y: 40.0, width: 200.0, height: 60.0}, b"Purchase\0".as_ptr() as *const i8)} == 1 {
                self.player.is_haste = true;
                self.player.haste_update_time = self.time_elapsed;
                self.player.coins -= 10;
                self.assets.kaching.play();
            }
            
            src = Rectangle::new(0.0, 0.0, 75.0, 75.0);
            dest = Rectangle::new(WINDOW_WIDTH as f32 - 155.0, 45.0, 50.0, 50.0);
            d.draw_texture_pro(&self.assets.coin, src, dest, Vector2::zero(), 0.0, Color::WHITE);
    
            unsafe {
                ffi::GuiEnable();
            }
    
            src = Rectangle::new(0.0, 0.0, self.assets.coin.width as f32, self.assets.coin.height as f32);
            dest = Rectangle::new(WINDOW_WIDTH as f32 - 600.0, 40.0, 50.0, 50.0);
            d.draw_texture_pro(&self.assets.coin, src, dest, Vector2::zero(), 0.0, Color::WHITE);
            text = format!("{}", self.player.coins);
            text_slice = text.as_str();
            d.draw_text_ex(&self.assets.font, text_slice, Vector2::new(WINDOW_WIDTH as f32 - 530.0, 50.0), 35.0, 1.0, Color::BLACK);
    
            src = Rectangle::new(0.0, 0.0, self.assets.key.width as f32, self.assets.key.height as f32);
            dest = Rectangle::new(WINDOW_WIDTH as f32 - 600.0, 120.0, 50.0, 50.0);
            d.draw_texture_pro(&self.assets.key, src, dest, Vector2::zero(), 0.0, Color::WHITE);
            text = format!("{}", self.player.keys);
            text_slice = text.as_str();
            d.draw_text_ex(&self.assets.font, text_slice, Vector2::new(WINDOW_WIDTH as f32 - 530.0, 130.0), 35.0, 1.0, Color::BLACK);
            
            if self.is_paused {
                src = Rectangle::new(50.0, 0.0, 50.0, 50.0);
                d.draw_texture_pro(&self.assets.pause_play_button_sprite_sheet, src, Self::PAUSE_PLAY_BUTTON_BOUNDS, Vector2::zero(), 0.0, Color::WHITE);
            } else {
                src = Rectangle::new(0.0, 0.0, 50.0, 50.0);
                d.draw_texture_pro(&self.assets.pause_play_button_sprite_sheet, src, Self::PAUSE_PLAY_BUTTON_BOUNDS, Vector2::zero(), 0.0, Color::WHITE);
            }
        }
    }
    fn update(&mut self, rl: &mut RaylibHandle) {
        let mouse_position = rl.get_mouse_position();
        if rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) && Self::PAUSE_PLAY_BUTTON_BOUNDS.check_collision_point_rec(mouse_position) {
            self.is_paused = !self.is_paused;
            self.assets.click.play();
        }
        if self.is_in_title_screen {
            if rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) && Self::START_BUTTON_BOUNDS.check_collision_point_rec(mouse_position) {
            self.is_in_title_screen = false;
            self.assets.click.play();
        }
        } else if !self.is_paused {
            self.time_elapsed += rl.get_frame_time();
            self.assets.background_music.update_stream();
    
            if self.gingerbread_men.is_empty() {
                self.special_gingerbread_man_counter += 1;
                for i in 0..2 {
                    let snowball_gun = SnowballGun::new(Self::SPAWN_POSITIONS[i as usize], &self.assets);
                    if self.special_gingerbread_man_counter >= 5 {
                        self.gingerbread_men.push(GingerbreadMan::new(Self::SPAWN_POSITIONS[i as usize], &self.assets, snowball_gun, &rl, true));
                        self.special_gingerbread_man_counter = 0;
                    } else {
                        self.gingerbread_men.push(GingerbreadMan::new(Self::SPAWN_POSITIONS[i as usize], &self.assets, snowball_gun, &rl, false));
                    }
                }
                self.player.health = Player::MAX_HEALTH;
            }
    
            self.player.update(rl, self.time_elapsed);
            if self.player.should_shoot {
                let angle_rad = self.player.snowball_gun.angle_deg * DEG2RAD as f32;
                let mut spawn_pos = self.player.snowball_gun.position;
                spawn_pos += Vector2::new(angle_rad.cos() * 100.0, angle_rad.sin() * 100.0);
                self.snowballs.push(Snowball::new(spawn_pos, self.player.snowball_gun.angle_deg, self.player.shooting_power, &self.assets, true));
                self.player.shooting_power = 0.0;
                self.player.should_shoot = false;
                self.assets.throw.play();
            }
            for snowball in &mut self.snowballs {
                snowball.update(rl, self.time_elapsed);
            }
            for gingerbread_man in &mut self.gingerbread_men {
                gingerbread_man.update(rl, self.time_elapsed, self.player.position + self.player.size / 2.0);
                if gingerbread_man.should_shoot {
                    let angle_rad = gingerbread_man.snowball_gun.angle_deg * DEG2RAD as f32;
                    let mut spawn_pos = gingerbread_man.snowball_gun.position;
                    spawn_pos += Vector2::new(angle_rad.cos() * 100.0, angle_rad.sin() * 100.0);
                    self.snowballs.push(Snowball::new(spawn_pos, gingerbread_man.snowball_gun.angle_deg, 100.0, &self.assets, false));
                    gingerbread_man.should_shoot = false;
                    self.assets.throw.play();
                }

                if gingerbread_man.should_be_destroyed {
                    let spawn_position = Vector2::new(gingerbread_man.position.x + 40.0, gingerbread_man.position.y + 150.0);
                    if gingerbread_man.is_special {
                        self.keys.push(Key::new(spawn_position, &self.assets));
                    } else {
                        self.coins.push(Coin::new(spawn_position, &self.assets));
                    }
                }
            }
            for coin in &mut self.coins {
                coin.update(rl, self.time_elapsed);
            }
            for key in &mut self.keys {
                key.update(rl, self.time_elapsed);
            }

            if self.player.health <= 0.0 {
                self.reset();
                self.assets.fail.play();
            }
    
            self.garbage_collect();
            self.check_for_collisions();
        }
    }
    fn garbage_collect(&mut self) {
        self.snowballs.retain(|snowball| !snowball.should_be_destroyed);
        self.gingerbread_men.retain(|gingerbread_man| !(gingerbread_man.health <= 0.0));
        self.coins.retain(|coin| !coin.should_be_destroyed);
        self.keys.retain(|key| !key.should_be_destroyed);
    }
    fn check_for_collisions(&mut self) {
        let player_rectangle = Rectangle::new(self.player.position.x, self.player.position.y, self.player.size.x, self.player.size.y);
        for gingerbread_man in &mut self.gingerbread_men {
            let gingerbread_man_rectangle = Rectangle::new(gingerbread_man.position.x, gingerbread_man.position.y, gingerbread_man.size.x, gingerbread_man.size.y);
            for snowball in &mut self.snowballs {
                let snowball_rectangle = Rectangle::new(snowball.position.x, snowball.position.y, snowball.size.x, snowball.size.y);
                if gingerbread_man_rectangle.check_collision_recs(&snowball_rectangle) && snowball.is_player_snowball {
                    gingerbread_man.health -= (snowball.shot_power / 100.0 * 10.0).floor();
                    snowball.should_be_destroyed = true;
                    self.assets.hit.play();
                }
            }
        }

        for snowball in &mut self.snowballs {
            let snowball_rectangle = Rectangle::new(snowball.position.x, snowball.position.y, snowball.size.x, snowball.size.y);
            if snowball_rectangle.check_collision_recs(&player_rectangle) && !snowball.is_player_snowball {
                if self.player.is_deflecting {
                    snowball.velocity.x *= -1.0;
                    snowball.is_player_snowball = true;
                } else {
                    self.player.health -= 10.0;
                    snowball.should_be_destroyed = true;
                }
                self.assets.hit.play();
            }
        }

        for coin in &mut self.coins {
            let coin_rectangle = Rectangle::new(coin.position.x, coin.position.y, coin.size.x, coin.size.y);
            if coin_rectangle.check_collision_recs(&player_rectangle) {
                self.player.coins += 1;
                coin.should_be_destroyed = true;
                self.assets.collect.play();
            }
        }

        for key in &mut self.keys {
            let key_rectangle = Rectangle::new(key.position.x, key.position.y, key.size.x, key.size.y);
            if key_rectangle.check_collision_recs(&player_rectangle) {
                self.player.keys += 1;
                key.should_be_destroyed = true;
                self.assets.collect.play();
            }
        }
    }
    fn reset(&mut self) {
        let player_snowball_gun: SnowballGun = SnowballGun::new(Vector2::new(0.0, 0.0), &self.assets);
        self.player = Player::new(&self.assets, player_snowball_gun);
        self.gingerbread_men.clear();
        self.snowballs.clear();
        self.coins.clear();
        self.keys.clear();
        self.is_in_title_screen = true;
        self.is_paused = false;
        self.special_gingerbread_man_counter = 0;
        self.assets.background_music.stop_stream();
        self.assets.background_music.play_stream();
        self.time_elapsed = 0.0;
    }
}

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(WINDOW_WIDTH, WINDOW_HEIGHT)
        .title("Snowball Fight")
        .build();
    rl.set_target_fps(DEFAULT_FPS as u32);
    let audio = RaylibAudio::init_audio_device()
        .expect("Failed to init audio...");
    let assets = Assets::load(&mut rl, &thread, &audio);
    let mut game = Game::new(assets);

    while !rl.window_should_close() {
        // UPDATE
        game.update(&mut rl);

        // DRAW
        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::BLACK);
        game.draw(&mut d);
    }
}
