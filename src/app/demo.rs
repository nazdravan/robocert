//! Înregistrarea demo-ului video, ca la Cangurul și Furnica: aplicația adevărată în
//! harness, cu timp simulat (un pas = un cadru), cadrele merg direct în ffmpeg.
//!
//! ROBOCERT_DEMO=<dosar cu voice.json> cargo test --release --bin robocert demo -- --ignored --nocapture
//!
//! Interfața se randează la 3840 × 2160, iar camera decupează din ea cadrul de
//! 1920 × 1080, deci textul apropiat rămâne clar. Rezultatul: <dosar>/parti/parte-<i>.mp4,
//! fără sunet; vocea și etichetele se pun la montaj.
//!
//! - `DEMO_PART=i/n` înregistrează doar partea i din n (de la 0): părțile pot rula în paralel;
//! - `DEMO_SHOTS=<dosar>` nu înregistrează, doar salvează cadrele de control din scenariu.

use super::*;
use egui::{Event, PointerButton};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use std::io::Write;
use std::process::{Child, Command, Stdio};

const FPS: f64 = 30.0;
const SIZE: Vec2 = vec2(1280.0, 720.0);
const PPP: f32 = 3.0;
const OUT: (u32, u32) = (1920, 1080);
/// Înălțimea unui rând și lățimea unei litere în editor, în puncte.
const LINE_H: f32 = 18.35;
const CHAR_W: f32 = 9.25;

/// Încadrarea camerei: colțul din stânga-sus și lățimea, în puncte (înălțimea e 9/16 din ea).
type Cam = (f32, f32, f32);
const FULL: Cam = (0.0, 0.0, 1280.0);
const FIELD: Cam = (320.0, 112.0, 960.0);
const BUTTONS: Cam = (0.0, 50.0, 800.0);
const CODE: Cam = (0.0, 235.0, 700.0);
const PROBLEMS: Cam = (0.0, 262.0, 760.0);
const MANUAL: Cam = (0.0, 55.0, 1110.0);

struct Rec<'a> {
    h: Harness<'a, RobocertApp>,
    /// Lipsește când se fac doar cadrele de control.
    ff: Option<Child>,
    /// Cadrele care se înregistrează; celelalte doar trec prin aplicație.
    part: std::ops::Range<u64>,
    frame: u64,
    mouse: Pos2,
    /// Camera: de unde pleacă, unde ajunge, când pornește și cât durează.
    cam: (Cam, Cam, f64, f64),
    click: Option<(f64, Pos2)>,
}

impl Rec<'_> {
    fn now(&self) -> f64 {
        self.frame as f64 / FPS
    }

    fn camera(&self) -> Cam {
        let (a, b, start, secs) = self.cam;
        let k = ((self.now() - start) / secs).clamp(0.0, 1.0) as f32;
        let k = k * k * k * (k * (k * 6.0 - 15.0) + 10.0);
        let mix = |a: f32, b: f32| a + (b - a) * k;
        (mix(a.0, b.0), mix(a.1, b.1), mix(a.2, b.2))
    }

    /// Pornește mișcarea camerei; scenariul continuă în timpul ei.
    fn look(&mut self, to: Cam, secs: f64) {
        self.cam = (self.camera(), to, self.now(), secs);
    }

    /// Cadrul final: decupajul camerei și cercul ultimului click.
    fn picture(&mut self) -> image::RgbaImage {
        use image::imageops::{FilterType, crop_imm, resize};
        let img = self.h.render().unwrap();
        let (x, y, w) = self.camera();
        let px = |v: f32| (v * PPP).round() as u32;
        let (cw, ch) = (px(w).min(img.width()), px(w * 9.0 / 16.0).min(img.height()));
        let (x0, y0) = (px(x).min(img.width() - cw), px(y).min(img.height() - ch));
        let mut out = resize(
            &crop_imm(&img, x0, y0, cw, ch).to_image(),
            OUT.0,
            OUT.1,
            FilterType::Triangle,
        );
        if let Some((t, at)) = self.click {
            let k = ((self.now() - t) / 0.45) as f32;
            if (0.0..1.0).contains(&k) {
                let scale = OUT.0 as f32 / cw as f32;
                let c = pos2(
                    (at.x * PPP - x0 as f32) * scale,
                    (at.y * PPP - y0 as f32) * scale,
                );
                ring(&mut out, c, 14.0 + 34.0 * k.sqrt(), 5.0, 0.9 * (1.0 - k));
            }
        }
        out
    }

    /// Un cadru: un pas al aplicației și, dacă e din partea cerută, imaginea lui spre ffmpeg.
    fn tick(&mut self) {
        self.h.step();
        if self.ff.is_some() && self.part.contains(&self.frame) {
            let img = self.picture();
            let pipe = self.ff.as_mut().unwrap().stdin.as_mut().unwrap();
            pipe.write_all(img.as_raw()).unwrap();
        }
        self.frame += 1;
    }

    /// Cadru de control, cu încadrarea camerei din acel moment.
    fn shot(&mut self, name: &str) {
        if let Ok(dir) = std::env::var("DEMO_SHOTS") {
            println!("{name}: {:.2} s", self.now());
            self.picture().save(format!("{dir}/{name}.png")).unwrap();
        }
    }

    fn event(&mut self, e: Event) {
        self.h.input_mut().events.push(e);
    }

    fn wait(&mut self, secs: f64) {
        for _ in 0..(secs * FPS).round() as u64 {
            self.tick();
        }
    }

    /// Așteaptă până la secunda `t` din voice.mp3.
    fn till(&mut self, t: f64) {
        if self.now() > t + 0.05 {
            println!("întârziere: {:.2} s la {t}", self.now() - t);
        }
        while self.now() < t {
            self.tick();
        }
    }

    /// Mută mausul lin până la `to`.
    fn move_to(&mut self, to: Pos2) {
        let from = self.mouse;
        let n = ((from.distance(to) / 900.0 * FPS as f32).clamp(6.0, 22.0)) as u32;
        for i in 1..=n {
            let k = i as f32 / n as f32;
            let k = k * k * (3.0 - 2.0 * k);
            self.mouse = from + (to - from) * k;
            self.event(Event::PointerMoved(self.mouse));
            self.tick();
        }
    }

    fn press(&mut self, pressed: bool) {
        if pressed {
            self.click = Some((self.now(), self.mouse));
        }
        self.event(Event::PointerButton {
            pos: self.mouse,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::default(),
        });
        self.tick();
    }

    fn click_at(&mut self, to: Pos2) {
        self.move_to(to);
        self.wait(0.07);
        self.press(true);
        self.press(false);
        self.wait(0.14);
    }

    /// Centrul elementului al cărui text conține `part`; după un hover, textul apare
    /// și în balonul de ajutor, dar butonul e primul.
    fn find(&self, part: &str) -> Pos2 {
        let exact = self.h.query_all_by_label(part).next();
        exact
            .or_else(|| self.h.query_all_by_label_contains(part).next())
            .unwrap_or_else(|| panic!("nu e „{part}” la {:.1} s", self.now()))
            .rect()
            .center()
    }

    fn click(&mut self, part: &str) {
        let at = self.find(part);
        self.click_at(at);
    }

    /// Mausul pe buton, fără click: butonul se aprinde cât timp vocea îl numește.
    fn hover(&mut self, part: &str) {
        let at = self.find(part);
        self.move_to(at);
    }

    /// Trage glisorul vitezei până la valoarea `v` (1–10).
    fn drag_speed(&mut self, v: f32) {
        let rect = self.h.get_by_role(egui::accesskit::Role::Slider).rect();
        let r = rect.height() / 2.5;
        let x = |v: f32| rect.left() + r + (v - 1.0) / 9.0 * (rect.width() - 2.0 * r);
        let from = self.h.state().s.speed;
        self.move_to(pos2(x(from), rect.center().y));
        self.press(true);
        self.move_to(pos2(x(v), rect.center().y));
        self.press(false);
        self.h.state_mut().s.speed = v;
    }

    fn key(&mut self, key: Key) {
        for pressed in [true, false] {
            self.event(Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: Modifiers::default(),
            });
        }
        self.tick();
        self.wait(0.12);
    }

    fn type_text(&mut self, text: &str) {
        for c in text.chars() {
            self.event(Event::Text(c.to_string()));
            self.tick();
            self.wait(0.1);
        }
    }

    /// Locul din editor de după `chars` litere ale primei apariții a lui `text`.
    fn text_pos(&self, text: &str, chars: f32) -> Pos2 {
        let code = &self.h.state().s.code;
        let at = code.find(text).unwrap();
        let line = code[..at].rfind('\n').map_or(0, |i| i + 1);
        let row = code[..at].matches('\n').count() as f32;
        let col = code[line..at].chars().count() as f32 + chars;
        let editor = self
            .h
            .get_by_role(egui::accesskit::Role::MultilineTextInput)
            .rect();
        editor.min + vec2(44.0 + CHAR_W * col, LINE_H * (row + 0.5))
    }

    /// Dublu-click pe cuvântul `text` din editor (prima apariție): îl selectează.
    fn select(&mut self, text: &str) {
        let at = self.text_pos(text, text.chars().count() as f32 / 2.0);
        self.wait(0.25);
        self.click_at(at);
        // Al doilea click, repede după primul: dublu-click pe cuvânt.
        self.press(true);
        self.press(false);
        self.wait(0.1);
    }

    fn idle(&self) -> bool {
        self.h.state().mode == Mode::Idle && self.h.state().anim.is_none()
    }

    fn until_idle(&mut self) {
        while !self.idle() {
            self.tick();
        }
        self.shot(&format!("gata-{:05.1}", self.now()));
    }
}

/// Un cerc portocaliu cu marginea netedă.
fn ring(img: &mut image::RgbaImage, c: Pos2, r: f32, width: f32, alpha: f32) {
    let m = r + width;
    let range = |v: f32, max: u32| {
        ((v - m).max(0.0) as u32)..(((v + m).max(0.0) as u32 + 1).min(max))
    };
    for y in range(c.y, img.height()) {
        for x in range(c.x, img.width()) {
            let d = (c.distance(pos2(x as f32 + 0.5, y as f32 + 0.5)) - r).abs();
            let a = (width / 2.0 + 0.5 - d).clamp(0.0, 1.0) * alpha;
            let p = img.get_pixel_mut(x, y);
            for (i, v) in [0xE0, 0x6C, 0x1B].into_iter().enumerate() {
                p[i] = (v as f32 * a + p[i] as f32 * (1.0 - a)).round() as u8;
            }
        }
    }
}

/// Momentele sunt secunde din voice.mp3: cuvântul care numește acțiunea, după Whisper
/// (words.txt din dosarul demo-ului).
fn scenario(r: &mut Rec<'_>, end: f64) {
    // Ce este: „Floare” e deja deschisă, robotul pornește imediat.
    r.till(0.3);
    r.click("Execută");
    r.look(FIELD, 1.8);
    r.till(6.0);
    r.shot("floare");
    r.till(11.8);
    r.until_idle();
    r.look(FULL, 3.0);
    // „deschide programele scrise în versiunea veche”: alt exemplu original.
    r.till(19.7);
    r.hover("Deschide");
    r.till(21.3);
    r.click("Exemple");
    r.click("Zigzag 2");
    r.drag_speed(10.0);
    r.click("Execută");

    // Primul program: comenzile arătate cât sunt numite.
    r.till(24.4);
    r.click("Stop");
    r.click("Nou");
    r.look(BUTTONS, 1.4);
    for (b, t) in [("PAS", 27.3), ("SALT", 30.4), ("ROTIRE 45", 34.7), ("ROTIRE 90", 35.9)] {
        r.till(t);
        r.hover(b);
    }
    r.shot("comenzi");
    r.till(40.0);
    r.click("CULOARE ▾");
    r.till(41.8);
    r.shot("culori");
    r.key(Key::Escape);

    // Octogonul, din butoane.
    r.till(43.0);
    for _ in 0..3 {
        r.click("SALT");
        r.wait(0.3);
    }
    r.till(46.3);
    r.click("CICLU. EXECUTA N");
    r.wait(0.2);
    r.shot("ciclu");
    let at = r.text_pos("4 ORI", 1.0);
    r.click_at(at);
    r.key(Key::Backspace);
    r.type_text("8");
    // Exemplul din ciclu se șterge, ca primul rând să fie culoarea.
    r.key(Key::Escape); // lista de variante propuse
    r.key(Key::ArrowDown);
    for _ in 0..3 {
        r.key(Key::Backspace);
    }
    r.click("CULOARE ▾");
    r.click("CULOARE+");
    for _ in 0..3 {
        r.click("PAS");
    }
    r.click("ROTIRE 45");
    r.wait(0.3);
    r.shot("octogon-cod");
    // Dacă un click a greșit rândul, mai bine se oprește aici decât în video.
    let body = "8 ORI\n    CULOARE+\n    PAS\n    PAS\n    PAS\n    ROTIRE 45\n";
    assert!(r.h.state().s.code.contains(body));
    assert_eq!(r.h.state().s.code.matches("PAS").count(), 3);
    assert!(r.h.state().analysis.errors.is_empty());

    // Execuția: rândul curent de aproape, apoi toată fereastra.
    r.drag_speed(5.0);
    r.till(54.8);
    r.click("Execută");
    r.till(55.9);
    r.look(CODE, 1.2);
    r.till(58.4);
    r.shot("rand-curent");
    r.till(59.8);
    r.look(FULL, 1.4);
    r.till(64.0);
    r.until_idle();
    for _ in 0..6 {
        r.click("Pas cu pas");
        r.wait(0.25);
    }
    r.shot("pas-cu-pas");
    r.till(69.0);
    r.drag_speed(8.0);
    r.till(71.4);
    r.click("⚡");
    r.till(72.4);
    r.click("Execută");
    r.wait(0.5);
    r.shot("instant");
    r.till(73.8);
    r.click("⚡");

    // Condiții: „Zigzag”; marginea, apoi NU E MARGINE în editor.
    r.till(74.6);
    r.click("Exemple");
    r.click("Zigzag");
    r.drag_speed(10.0);
    r.click("Execută");
    r.look(FIELD, 1.6);
    r.till(79.0);
    r.shot("margine");
    r.till(80.6);
    r.look(CODE, 1.3);
    r.till(83.6);
    r.shot("conditie");
    r.till(85.6);
    r.look(FIELD, 1.4);
    r.till(90.2);
    r.until_idle();

    // Regimul manual, cu înregistrare.
    r.look(MANUAL, 1.4);
    r.click("Nou");
    r.till(92.7);
    r.click("✋");
    r.till(94.9);
    for _ in 0..2 {
        r.click("↑ PAS");
        r.wait(0.15);
    }
    r.till(97.1);
    r.click("Înregistrează algoritmul");
    r.till(98.4);
    for b in ["↻ ROTIRE 45", "↑ PAS", "↑ PAS", "↻ ROTIRE 45", "↑ PAS"] {
        r.click(b);
        r.wait(0.15);
    }
    r.till(102.2);
    r.shot("manual");
    r.click("✋");

    // Analizorul: ROTIRE devine ROTIRA, apoi „Corectează” când e numit.
    r.look(PROBLEMS, 1.4);
    r.till(104.3);
    r.select("ROTIRE");
    r.type_text("ROTIRA");
    r.wait(0.4);
    r.shot("typo");
    r.till(109.6);
    r.hover("Corectează →");
    r.till(111.9);
    r.click("Corectează →");
    r.wait(0.2);
    r.shot("corectat");
    r.till(113.0);
    r.look(FULL, 1.6);

    // Limbi: meniul, apoi „Poligon” cu comenzi în engleză și tema întunecată.
    r.till(115.2);
    r.click("🌐");
    for (l, t) in [("Română", 116.2), ("English", 117.0), ("Русский", 117.7)] {
        r.till(t);
        let at = r.h.query_all_by_label(l).last().unwrap().rect().center();
        r.move_to(at);
    }
    r.shot("limbi");
    r.till(118.2);
    r.click("English");
    r.key(Key::Escape);
    r.till(119.0);
    r.click("Examples");
    r.click("Polygon");
    r.till(120.4);
    r.click("Run");
    r.till(121.9);
    r.click("Settings");
    r.till(123.0);
    r.click("Dark");
    r.till(124.2);
    // Click în afară: Esc ar închide meniul, dar ar opri și programul.
    r.click_at(pos2(SIZE.x - 60.0, SIZE.y - 90.0));
    r.till(125.6);
    r.click("⚡");
    r.move_to(pos2(SIZE.x - 60.0, SIZE.y - 90.0));
    r.till(end - 0.1);
    r.shot("final");
    assert!(matches!(r.h.state().status, Status::Finished));
    r.till(end);
}

#[test]
#[ignore = "înregistrează demo-ul video; vezi antetul fișierului"]
fn demo() {
    let dir = PathBuf::from(
        std::env::var("ROBOCERT_DEMO").expect("ROBOCERT_DEMO = dosarul cu voice.json"),
    );
    let json = std::fs::read_to_string(dir.join("voice.json")).unwrap();
    let duration = json.split("\"duration\":").nth(1).unwrap();
    let duration: f64 = duration[..duration.find(',').unwrap()].trim().parse().unwrap();
    let end = duration + 3.5;
    let total = (end * FPS).ceil() as u64;
    let part = std::env::var("DEMO_PART").unwrap_or("0/1".into());
    let (i, n) = part.split_once('/').unwrap();
    let (i, n): (u64, u64) = (i.parse().unwrap(), n.parse().unwrap());

    let mut h = Harness::builder()
        .with_size(SIZE)
        .with_pixels_per_point(PPP)
        .with_step_dt((1.0 / FPS) as f32)
        .wgpu()
        .build_eframe(|cc| RobocertApp::new(cc, None));
    h.ctx.set_theme(ThemePreference::Light);
    {
        let s = &mut h.state_mut().s;
        s.theme = ThemeChoice::Light;
        s.code = examples::code(5, Lang::Ro); // „Floare”
        s.speed = 8.0;
        s.instant = false;
    }
    h.state_mut().example = Some(5);
    h.run_steps(3);

    let ff = std::env::var("DEMO_SHOTS").is_err().then(|| {
        std::fs::create_dir_all(dir.join("parti")).unwrap();
        Command::new("ffmpeg")
            .args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgba"])
            .args(["-s", &format!("{}x{}", OUT.0, OUT.1), "-r", &FPS.to_string(), "-i", "-"])
            // Matricea se declară, altfel playerele ghicesc și culorile se schimbă.
            .args(["-vf", "scale=out_color_matrix=bt709:out_range=tv"])
            .args(["-colorspace", "bt709", "-color_primaries", "bt709"])
            .args(["-color_trc", "bt709", "-color_range", "tv"])
            .args(["-c:v", "libx264", "-preset", "veryfast", "-crf", "10"])
            .args(["-g", "30", "-pix_fmt", "yuv420p"])
            .arg(dir.join(format!("parti/parte-{i}.mp4")))
            .stdin(Stdio::piped())
            .spawn()
            .expect("ffmpeg")
    });
    let mut r = Rec {
        h,
        ff,
        part: total * i / n..total * (i + 1) / n,
        frame: 0,
        mouse: pos2(SIZE.x * 0.5, SIZE.y * 0.3),
        cam: (FULL, FULL, 0.0, 1.0),
        click: None,
    };
    scenario(&mut r, end);
    println!("cadre: {} din {total}", r.frame);
    if let Some(mut ff) = r.ff.take() {
        drop(ff.stdin.take());
        assert!(ff.wait().unwrap().success());
    }
}
