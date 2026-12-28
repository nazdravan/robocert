//! Mașina virtuală care execută un `Program` câte o acțiune pe rând,
//! pentru a putea anima robocert și a evidenția linia curentă.

use crate::lang::{Instr, Program};
use crate::world::{Move, World, WorldError};

/// Adâncimea maximă a apelurilor de proceduri („Stack-ul este umplut”).
pub const MAX_CALL_DEPTH: usize = 10_000;

/// Câte cicluri pot fi deschise deodată. Se ajunge aici doar cu cicluri încrucișate
/// prin text care nu se mai închid; altfel stiva ar crește la nesfârșit.
pub const MAX_OPEN_LOOPS: usize = 100_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeError {
    OutOfField,
    StackOverflow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tick {
    /// S-a executat o acțiune pe linia dată.
    Moved(Move, usize),
    /// Bugetul de instrucțiuni s-a terminat fără nicio acțiune (ex. ciclu gol).
    Busy,
    Finished,
    Failed(RuntimeError, usize),
}

pub struct Vm {
    program: Program,
    pc: usize,
    calls: Vec<usize>,
    /// Ciclurile deschise: începutul (pc) și repetările rămase (`None` = „cît timp”).
    loops: Vec<(usize, Option<u32>)>,
    /// Câte cicluri erau deschise la fiecare apel de procedură.
    loop_base: Vec<usize>,
    done: bool,
}

impl Vm {
    pub fn new(program: Program) -> Vm {
        let pc = program.entry;
        Vm {
            program,
            pc,
            calls: Vec::new(),
            loops: Vec::new(),
            loop_base: Vec::new(),
            done: false,
        }
    }

    /// Execută instrucțiuni până la prima acțiune (sau până se termină bugetul).
    pub fn tick(&mut self, world: &mut World, budget: usize) -> Tick {
        if self.done {
            return Tick::Finished;
        }
        for _ in 0..budget {
            let line = self.program.lines[self.pc];
            match self.program.code[self.pc].clone() {
                Instr::Act(a) => match world.apply(a) {
                    Ok(m) => {
                        self.pc += 1;
                        return Tick::Moved(m, line);
                    }
                    Err(WorldError::OutOfField) => {
                        return self.fail(RuntimeError::OutOfField, line);
                    }
                },
                Instr::LoopCount(n) => {
                    if self.loops.len() >= MAX_OPEN_LOOPS {
                        return self.fail(RuntimeError::StackOverflow, line);
                    }
                    self.loops.push((self.pc, Some(n)));
                    self.pc += 1;
                }
                Instr::LoopWhile(c, exit) => {
                    if world.check(c) {
                        if self.loops.len() >= MAX_OPEN_LOOPS {
                            return self.fail(RuntimeError::StackOverflow, line);
                        }
                        self.loops.push((self.pc, None));
                        self.pc += 1;
                    } else {
                        self.pc = exit;
                    }
                }
                Instr::EndLoop => {
                    let base = self.loop_base.last().copied().unwrap_or(0);
                    // Fără ciclu deschis (o săritură prin text a intrat în corpul
                    // ciclului): SFÎRȘITUL nu face nimic.
                    if self.loops.len() <= base {
                        self.pc += 1;
                        continue;
                    }
                    match self.loops.pop().expect("ciclu deschis") {
                        (head, None) => self.pc = head,
                        (head, Some(n)) if n > 1 => {
                            self.loops.push((head, Some(n - 1)));
                            self.pc = head + 1;
                        }
                        _ => self.pc += 1,
                    }
                }
                Instr::Jump(t) => self.pc = t,
                Instr::JumpUnless(c, t) => {
                    self.pc = if world.check(c) { self.pc + 1 } else { t };
                }
                Instr::Call(t) => {
                    if self.calls.len() >= MAX_CALL_DEPTH {
                        return self.fail(RuntimeError::StackOverflow, line);
                    }
                    self.calls.push(self.pc + 1);
                    self.loop_base.push(self.loops.len());
                    self.pc = t;
                }
                Instr::Return => match self.calls.pop() {
                    Some(back) => {
                        // Ciclurile lăsate deschise în procedură se închid odată cu ea.
                        let base = self.loop_base.pop().unwrap_or(0);
                        self.loops.truncate(base);
                        self.pc = back;
                    }
                    None => {
                        self.done = true;
                        return Tick::Finished;
                    }
                },
                Instr::Halt => {
                    self.done = true;
                    return Tick::Finished;
                }
            }
        }
        Tick::Busy
    }

    fn fail(&mut self, e: RuntimeError, line: usize) -> Tick {
        self.done = true;
        Tick::Failed(e, line)
    }
}

/// Rulează un program până la capăt (folosit la teste).
#[cfg(test)]
pub fn run_to_end(vm: &mut Vm, world: &mut World, max_actions: usize) -> Tick {
    let mut actions = 0;
    loop {
        match vm.tick(world, 100_000) {
            Tick::Moved(..) => {
                actions += 1;
                if actions >= max_actions {
                    return Tick::Busy;
                }
            }
            Tick::Busy => return Tick::Busy,
            t => return t,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lang::compile;
    use crate::world::Action;

    fn run(src: &str, w: i32, h: i32) -> (World, Tick) {
        let mut vm = Vm::new(compile(src).unwrap());
        let mut world = World::new(w, h);
        let t = run_to_end(&mut vm, &mut world, 1_000_000);
        (world, t)
    }

    fn run_example(name: &str, w: i32, h: i32) -> (World, Tick) {
        let file = format!("{}/examples/{name}.rbc", env!("CARGO_MANIFEST_DIR"));
        run(&crate::rbc::read(&std::fs::read(file).unwrap()), w, h)
    }

    /// Numerele vin din simularea de referință `tools/ref-sim.py` (câmp 16 × 20).
    #[test]
    fn examples_match_reference() {
        for (name, segs) in [
            ("mnogougolnik", 112),
            ("pokanekrai1", 80),
            ("spiral", 72),
            ("spiral2", 59),
            ("tsvetok", 41),
            ("zigzag", 196),
            // Corectat (tests/exemple.rs): aceleași linii ca originalul, dar fără eroare.
            ("zigzag2", 191),
        ] {
            let (w, t) = run_example(name, 16, 20);
            assert_eq!(t, Tick::Finished, "{name}");
            assert_eq!(w.segments.len(), segs, "{name}");
        }
    }

    /// Exemplele traduse desenează exact ca originalele.
    #[test]
    fn translated_examples_draw_the_same() {
        for (name, bytes) in crate::EXAMPLES {
            let src = crate::rbc::read(bytes);
            let (w, t) = run(&src, 16, 20);
            for kw in [&crate::lang::RO, &crate::lang::EN, &crate::lang::RU] {
                let (w2, t2) = run(&crate::lang::translate(&src, kw), 16, 20);
                assert_eq!(t, t2, "{name}, {}", kw.begin);
                assert_eq!(w.segments, w2.segments, "{name}, {}", kw.begin);
                assert_eq!((w.pos, w.dir, w.destroyed), (w2.pos, w2.dir, w2.destroyed), "{name}");
            }
        }
    }

    /// Originalul iese din câmp la sfârșit; exemplul corectat desenează exact
    /// aceleași linii și se termină în același colț.
    #[test]
    fn zigzag2_fix_keeps_the_original_drawing() {
        let original = crate::rbc::read(include_bytes!("../tests/originale/zigzag2.rbc"));
        let (old, t) = run(&original, 16, 20);
        assert!(matches!(t, Tick::Failed(RuntimeError::OutOfField, _)), "{t:?}");
        assert_eq!((old.segments.len(), old.pos), (191, (0, 20)));
        let (new, t) = run_example("zigzag2", 16, 20);
        assert_eq!(t, Tick::Finished);
        assert_eq!(new.segments, old.segments);
        assert_eq!(new.pos, old.pos);
    }

    #[test]
    fn endless_loop_without_movement_is_busy_not_hang() {
        // În nodul (1, 1) robotul nu vede nici margine, nici linie: se rotește la nesfârșit.
        let src = "НАЧАЛО АЛГОРИТМА\nПОВОРОТ 45\nПРЫЖОК\nЦИКЛ. ВЫПОЛНЯТЬ ПОКА НЕ ЛИНИЯ\nПОВОРОТ 90\nКОНЕЦ ЦИКЛА\nКОНЕЦ АЛГОРИТМА";
        let mut vm = Vm::new(compile(src).unwrap());
        let mut world = World::new(16, 20);
        // Rotirile sunt acțiuni: fiecare tick întoarce imediat, fără blocare.
        for _ in 0..1000 {
            assert!(matches!(vm.tick(&mut world, 10_000), Tick::Moved(..)));
        }
        let empty = "НАЧАЛО АЛГОРИТМА\nЦИКЛ. ВЫПОЛНЯТЬ ПОКА НЕ КРАЙ\nКОНЕЦ ЦИКЛА\nКОНЕЦ АЛГОРИТМА";
        let mut vm = Vm::new(compile(empty).unwrap());
        assert_eq!(vm.tick(&mut world, 10_000), Tick::Busy);
    }

    #[test]
    fn out_of_field_reports_source_line() {
        let (_, t) = run("НАЧАЛО АЛГОРИТМА\nПОВОРОТ 90\nПОВОРОТ 90\nПОВОРОТ 90\nПРЫЖОК\nКОНЕЦ АЛГОРИТМА", 16, 20);
        assert_eq!(t, Tick::Failed(RuntimeError::OutOfField, 5));
    }

    #[test]
    fn small_field_fails_cleanly() {
        // zigzag2 sare întâi de 13 ori spre dreapta: nu încape în 4 × 4.
        let (_, t) = run_example("zigzag2", 4, 4);
        assert!(matches!(t, Tick::Failed(RuntimeError::OutOfField, _)), "{t:?}");
    }

    #[test]
    fn tsvetok_ends_with_robot_destroyed() {
        let (w, _) = run_example("tsvetok", 16, 20);
        assert!(w.destroyed);
    }

    #[test]
    fn non_moving_actions_are_reported() {
        let src = "НАЧАЛО АЛГОРИТМА\nЦВЕТ=КРАСНЫЙ\nУНИЧТОЖИТЬ\nКОНЕЦ АЛГОРИТМА";
        let mut vm = Vm::new(compile(src).unwrap());
        let mut world = World::new(16, 20);
        assert!(matches!(vm.tick(&mut world, 100), Tick::Moved(m, 2) if m.action == Action::SetColor(crate::world::Color::Red)));
        assert!(matches!(vm.tick(&mut world, 100), Tick::Moved(m, 3) if m.action == Action::Destroy));
        assert_eq!(vm.tick(&mut world, 100), Tick::Finished);
    }

    #[test]
    fn recursion_overflows_cleanly() {
        let src = "ПРОЦЕДУРА А\nВЫПОЛНИТЬ А\nКОНЕЦ ПРОЦЕДУРЫ\nНАЧАЛО АЛГОРИТМА\nВЫПОЛНИТЬ А\nКОНЕЦ АЛГОРИТМА";
        let (_, t) = run(src, 16, 20);
        assert!(matches!(t, Tick::Failed(RuntimeError::StackOverflow, 2) | Tick::Busy), "{t:?}");
    }

    /// ALTFEL sare în mijlocul unui ciclu cu număr: contorul lipsește.
    const INTO_LOOP: &str = "НАЧАЛО АЛГОРИТМА\nУСЛОВИЕ. ЕСЛИ КРАЙ\nТОГДА\nЦИКЛ. ВЫПОЛНИТЬ 2 РАЗ\nИНАЧЕ\nШАГ\nКОНЕЦ ЦИКЛА\nКОНЕЦ УСЛОВИЯ\nКОНЕЦ АЛГОРИТМА";

    #[test]
    fn jump_into_counted_loop_does_not_panic() {
        let (w, t) = run(INTO_LOOP, 16, 20);
        assert_eq!(t, Tick::Finished);
        assert_eq!(w.pos, (1, 0));
    }

    #[test]
    fn jump_into_counted_loop_is_warned() {
        let a = crate::lang::analyze(INTO_LOOP);
        assert!(a.warnings.iter().any(|w| w.kind == crate::check::WarningKind::CycleClosedInsideCondition), "{:?}", a.warnings);
    }


    /// Un ciclu cu număr închis de `КОНЕЦ ЦИКЛА`-ul altui ciclu (încrucișare prin text):
    /// ca în `tools/ref-sim.py`, `КОНЕЦ ЦИКЛА` închide ciclul din vârful stivei.
    #[test]
    fn crossed_counted_loops_finish_like_reference() {
        let src = "НАЧАЛО АЛГОРИТМА\nЦИКЛ. ВЫПОЛНИТЬ 2 РАЗ\nЦИКЛ. ВЫПОЛНИТЬ 3 РАЗ\nУСЛОВИЕ. ЕСЛИ КРАЙ\nТОГДА\nШАГ\nКОНЕЦ ЦИКЛА\nИНАЧЕ\nПРЫЖОК\nКОНЕЦ УСЛОВИЯ\nПОВОРОТ 90\nКОНЕЦ ЦИКЛА\nКОНЕЦ АЛГОРИТМА";
        let (w, t) = run(src, 16, 20);
        assert_eq!(t, Tick::Finished);
        assert_eq!(w.pos, (0, 1));
        assert_eq!(w.jumps.len(), 3);
        assert!(w.segments.is_empty());
    }

    /// Un ciclu infinit cu SALT nu umple memoria: salturile se țin o singură dată.
    #[test]
    fn endless_jumps_stay_bounded() {
        let src = "НАЧАЛО АЛГОРИТМА\nЦИКЛ. ВЫПОЛНЯТЬ ПОКА НЕ ЛИНИЯ\nПРЫЖОК\nПОВОРОТ 90\nПОВОРОТ 90\nКОНЕЦ ЦИКЛА\nКОНЕЦ АЛГОРИТМА";
        let mut vm = Vm::new(compile(src).unwrap());
        let mut world = World::new(16, 20);
        assert_eq!(run_to_end(&mut vm, &mut world, 200_000), Tick::Busy);
        assert_eq!(world.jumps.len(), 1);
    }
}
