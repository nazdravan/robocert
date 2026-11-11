//! Mașina virtuală care execută un `Program` câte o acțiune pe rând,
//! pentru a putea anima robocert și a evidenția linia curentă.

use crate::lang::{Instr, Program};
use crate::world::{Move, World, WorldError};

/// Adâncimea maximă a apelurilor de proceduri („Stack-ul este umplut”).
pub const MAX_CALL_DEPTH: usize = 10_000;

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
    counts: Vec<u32>,
    done: bool,
}

impl Vm {
    pub fn new(program: Program) -> Vm {
        let pc = program.entry;
        Vm {
            program,
            pc,
            calls: Vec::new(),
            counts: Vec::new(),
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
                Instr::PushCount(n) => {
                    self.counts.push(n);
                    self.pc += 1;
                }
                Instr::CountDown(end) => match self.counts.last_mut() {
                    // Fără contor (o săritură prin text a intrat în mijlocul
                    // ciclului): ciclul se consideră terminat, ca să nu blocăm elevul.
                    None => self.pc = end,
                    Some(0) => {
                        self.counts.pop();
                        self.pc = end;
                    }
                    Some(top) => {
                        *top -= 1;
                        self.pc += 1;
                    }
                },
                Instr::Jump(t) => self.pc = t,
                Instr::JumpUnless(c, t) => {
                    self.pc = if world.check(c) { self.pc + 1 } else { t };
                }
                Instr::Call(t) => {
                    if self.calls.len() >= MAX_CALL_DEPTH {
                        return self.fail(RuntimeError::StackOverflow, line);
                    }
                    self.calls.push(self.pc + 1);
                    self.pc = t;
                }
                Instr::Return => match self.calls.pop() {
                    Some(back) => self.pc = back,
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

    /// Numerele vin din `docs/plans/2026-11-29-ref-sim.py` (câmp 16 × 20).
    #[test]
    fn examples_match_reference() {
        for (name, segs) in [
            ("mnogougolnik", 112),
            ("pokanekrai1", 80),
            ("spiral", 72),
            ("spiral2", 59),
            ("tsvetok", 41),
            ("zigzag", 196),
        ] {
            let (w, t) = run_example(name, 16, 20);
            assert_eq!(t, Tick::Finished, "{name}");
            assert_eq!(w.segments.len(), segs, "{name}");
        }
    }

    #[test]
    fn zigzag2_stops_at_bottom_left_like_reference() {
        let (w, t) = run_example("zigzag2", 16, 20);
        assert!(matches!(t, Tick::Failed(RuntimeError::OutOfField, _)), "{t:?}");
        assert_eq!(w.segments.len(), 191);
        assert_eq!(w.pos, (0, 20));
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

}
