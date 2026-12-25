//! LOCAL ONLY: a whole walker in random scenes, by random keys or along a
//! script's route, looking for panics, frames that never end and places that
//! aren't numbers.
#![allow(clippy::all, clippy::pedantic)]
use super::scene_lab::{Dice, REACH, scene};
use super::{Bench, ScriptWalk, edge::followed, moved, rest::with_body, stepped};
use crate::{Act, ActSet, Vec3};
use eq_client_assets::body::DefinitionRadius;
use eq_client_assets::ui::InstalledClient;
use eq_client_core::StepCommand;
use eq_client_core::movement::navmesh::{NavMesh, Settings};
use eq_client_core::movement::{
    AirborneController, CollisionMesh, CollisionWorld, Liquid, Liquids, SurfaceRegion,
};
use std::collections::BTreeMap;
use std::ops::Range;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Liquids that fill boxes, as in the core crate's own tests.
#[derive(Clone)]
struct Boxes(Vec<(Vec3, Vec3, Liquid)>);

fn span(from: Vec3, to: Vec3, low: Vec3, high: Vec3) -> Option<Range<f64>> {
    let path = to.as_dvec3() - from.as_dvec3();
    let (mut enter, mut leave) = (0.0_f64, 1.0_f64);
    for axis in 0..3 {
        let (low, high) = (f64::from(low[axis]), f64::from(high[axis]));
        let from = f64::from(from[axis]);
        if path[axis] == 0.0 {
            if !(low..=high).contains(&from) {
                return None;
            }
            continue;
        }
        let (a, b) = ((low - from) / path[axis], (high - from) / path[axis]);
        enter = enter.max(a.min(b));
        leave = leave.min(a.max(b));
    }
    (enter <= leave).then_some(enter..leave)
}

impl Liquids for Boxes {
    fn body_region(&self, origin: Vec3) -> Option<u8> {
        Some(if self.liquid_at(origin).is_some() {
            5
        } else {
            0
        })
    }
    fn liquid_at(&self, point: Vec3) -> Option<Liquid> {
        let holds = |at: &&(Vec3, Vec3, Liquid)| point.cmpge(at.0).all() && point.cmple(at.1).all();
        self.0.iter().find(holds).map(|at| at.2)
    }
    fn surface_region(&self, at: Vec3) -> Option<SurfaceRegion> {
        let _ = at;
        None
    }
    fn segment_known(&self, from: Vec3, to: Vec3) -> bool {
        from.is_finite() && to.is_finite()
    }
    fn passes_through(&self, from: Vec3, to: Vec3, liquid: Liquid) -> bool {
        self.0
            .iter()
            .any(|at| at.2 == liquid && span(from, to, at.0, at.1).is_some())
    }
    fn first_outside(&self, from: Vec3, to: Vec3, liquid: Liquid) -> Option<Range<f64>> {
        let mut spans: Vec<_> = self
            .0
            .iter()
            .filter(|at| at.2 == liquid)
            .filter_map(|at| span(from, to, at.0, at.1))
            .collect();
        spans.sort_by(|a, b| a.start.total_cmp(&b.start));
        let mut at = 0.0;
        for span in spans {
            if span.start > at {
                return Some(at..span.start);
            }
            at = f64::max(at, span.end);
        }
        (at < 1.0).then_some(at..1.0)
    }
    fn water_surface_exit(&self, from: Vec3, to: Vec3) -> bool {
        self.liquid_at(from) == Some(Liquid::Water) && self.liquid_at(to).is_none()
    }
    fn liquid_surface(&self, top: Vec3, bottom: f32) -> Option<(f32, Liquid)> {
        self.0
            .iter()
            .filter(|(low, high, _)| {
                (low.x..=high.x).contains(&top.x)
                    && (low.z..=high.z).contains(&top.z)
                    && high.y < top.y
                    && high.y > bottom
            })
            .map(|at| (at.1.y, at.2))
            .max_by(|a, b| a.0.total_cmp(&b.0))
    }
    fn within(&self, low: Vec3, high: Vec3) -> Option<Box<dyn Liquids>> {
        let near: Vec<_> = self
            .0
            .iter()
            .filter(|at| at.0.cmple(high).all() && at.1.cmpge(low).all())
            .copied()
            .collect();
        (!near.is_empty()).then(|| Box::new(Self(near)) as _)
    }
}

#[derive(Default)]
struct Tally(Mutex<BTreeMap<String, (u64, u64)>>);
impl Tally {
    fn add(&self, what: impl Into<String>, seed: u64) {
        let mut all = self.0.lock().unwrap();
        let entry = all.entry(what.into()).or_insert((0, seed));
        entry.0 += 1;
        entry.1 = entry.1.min(seed);
    }
}

thread_local! {
    static LAST: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

fn run_seed(seed: u64, tally: &Tally, loud: bool) {
    let mut dice = Dice::new(seed);
    let scene = scene(&mut dice);
    let Ok(world) = CollisionWorld::new(scene.ground.iter().copied()) else {
        return;
    };
    let mut world = world.with_ladders(scene.ladders.iter().cloned());
    if !scene.water.is_empty() {
        let liquid = |lava: bool| if lava { Liquid::Lava } else { Liquid::Water };
        world = world.with_liquids(Boxes(
            scene
                .water
                .iter()
                .map(|at| (at.0, at.1, liquid(at.2)))
                .collect(),
        ));
    }
    let mut leaves = Vec::new();
    for (id, leaf) in &scene.doors {
        if let Ok(leaf) = CollisionMesh::new(leaf.clone()) {
            leaves.push((*id, Arc::new(leaf)));
        }
    }
    let bare = world.clone();
    let shaped = !dice.one_in(4);
    if shaped {
        world = with_body(world);
    }
    let spot = |dice: &mut Dice| {
        let corner = Vec3::from_array(scene.ground[dice.below(scene.ground.len())][dice.below(3)]);
        let near = match dice.below(4) {
            0 => corner + dice.spot(2.0, -2.0, 6.0),
            _ => dice.spot(REACH, -8.0, 20.0) + scene.shift,
        };
        world
            .ground(near, 10.0, 60.0)
            .map_or(near, |floor| near.with_y(floor))
    };
    let start = spot(&mut dice);
    let generation = |dice: &mut Dice| match dice.below(5) {
        0 | 1 => InstalledClient::EqMac,
        _ => InstalledClient::Titanium,
    };
    let build = |dice: &mut Dice| {
        let mut bench = Bench::new(
            world.clone(),
            start + Vec3::Y * 3.0,
            dice.between(0.0, 512.0),
        );
        bench.controls.granted.speed = Some([6.0, 20.0, 29.6, 60.0, 200.0][dice.below(5)]);
        if !dice.one_in(5) {
            bench.controls.vertical.airborne = Some(AirborneController::default());
        }
        bench.client = generation(dice);
        bench
    };

    // By random keys.
    let mut bench = build(&mut dice);
    bench.collision.set_door_obstacles(leaves.clone());
    if dice.one_in(4) {
        bench.model = crate::body_model::NativeBody::read(
            DefinitionRadius::for_testing(3.0),
            "",
            "HUM",
            super::model_identity(&bench.online.world).unwrap(),
        );
    }
    bench.auto.duck = dice.one_in(2);
    bench.auto.stand = dice.one_in(2);
    for fix in eq_client_core::qol::Fix::ALL {
        if dice.one_in(2) {
            bench.qol = flipped(&bench.qol, fix);
        }
    }
    let usual = [0.004, 0.016_667, 0.033, 0.1][dice.below(4)];
    let mut waiting = Vec::new();
    for tick in 0..900_u32 {
        if dice.one_in(12) {
            bench.release();
            let held: Vec<Act> = (0..dice.below(4))
                .map(|_| Act::ALL[dice.below(14)])
                .collect();
            bench.hold(&held);
        }
        if dice.one_in(150) {
            bench.controls.granted.speed = [None, Some(0.0), Some(6.0), Some(40.0)][dice.below(4)];
        }
        if dice.one_in(200) {
            bench.auto.duck = !bench.auto.duck;
        }
        if dice.one_in(120) {
            // A door opens or shuts, wherever the walker stands.
            let shown = leaves.iter().filter(|_| dice.one_in(2)).cloned().collect();
            bench.collision.set_door_obstacles(shown);
        }
        bench.viewing.yaw = if dice.one_in(20) {
            dice.between(-7.0, 7.0)
        } else {
            bench.viewing.yaw
        };
        bench.viewing.look = dice.between(-1.5, 1.5);
        let frame = match dice.below(60) {
            0 => 0.0,
            1 => 0.000_001,
            2 => 0.5,
            3 => dice.between(0.0, 3.0),
            _ => usual,
        };
        let began = Instant::now();
        let sent = bench.frame(Duration::from_secs_f32(frame));
        let took = began.elapsed();
        if took > Duration::from_millis(500) {
            tally.add(
                format!("a frame took over {} ms", took.as_millis() / 500 * 500),
                seed,
            );
            if loud {
                println!(
                    "tick {tick}: {took:?} for a frame of {frame} s at {}",
                    bench.origin()
                );
            }
        }
        for command in sent {
            if let Some(request) = moved(command.clone()) {
                let at = request.command.position;
                if ![at.x, at.y, at.z, at.heading]
                    .iter()
                    .all(|part| part.is_finite())
                {
                    tally.add("asks for a place that is no number", seed);
                }
                waiting.push(request);
            } else if let Some(turned) = stepped(command)
                && let StepCommand::Turn { heading, .. } = turned.command
            {
                if !heading.is_finite() {
                    tally.add("turns to a heading that is no number", seed);
                }
                bench.accept_turn(turned.stamp, heading);
            }
        }
        // The session answers at once, late or not at all.
        if !dice.one_in(8) {
            for request in std::mem::take(&mut waiting) {
                match dice.below(30) {
                    0 => bench.refuse(&request, "test"),
                    1 => (),
                    _ => bench.accept(&request),
                }
            }
        }
        if !bench.origin().is_finite() || !bench.drawn.translation.is_finite() {
            tally.add("stands at a place that is no number", seed);
            break;
        }
    }
    let far = bench.origin().distance(start);
    tally.add(
        if far < 1.0 {
            "keys: hardly moved"
        } else {
            "keys: moved"
        },
        seed,
    );

    // Along a script's route.
    if !shaped || !scene.doors.is_empty() {
        return;
    }
    let sizes = Settings {
        cell_size: 0.25,
        tile: 16.0,
        steps_over: 1.9,
        ..Settings::walker(6.0)
    };
    let cancel = AtomicBool::new(false);
    for _ in 0..2 {
        let (mesh, _) = NavMesh::build_in(&scene.ground, Some(&world), &sizes, 1, &cancel).unwrap();
        let goal = spot(&mut dice);
        let mut bench = build(&mut dice);
        bench.client = InstalledClient::Titanium;
        bench.controls.granted.speed = Some([20.0, 29.6][dice.below(2)]);
        if dice.one_in(3) {
            bench.script.drops = Some((Arc::default(), dice.one_in(2)));
        }
        let frame = [0.016_667, 0.05, 0.1][dice.below(3)];
        let began = Instant::now();
        let end = catch_unwind(AssertUnwindSafe(|| {
            followed(
                bench,
                (mesh, &bare),
                goal,
                Duration::from_secs_f32(frame),
                eq_client_core::movement::Leap::over_any_gap,
                |_, feet| assert!(feet.is_finite(), "no number"),
            )
        }));
        if loud {
            println!("walk from {start} to {goal}: {:?}", end.as_ref().ok());
        }
        match end {
            Ok(Ok(_)) => tally.add("walk: arrived", seed),
            Ok(Err(why)) => {
                let why: String = why
                    .chars()
                    .take_while(|at| at.is_alphabetic() || *at == ' ')
                    .collect();
                tally.add(format!("walk: {why}"), seed);
            }
            Err(_) => {
                let what = LAST.with(|last| last.borrow().clone());
                let what: String = what
                    .split(" at ")
                    .next()
                    .unwrap_or("")
                    .chars()
                    .take(160)
                    .collect();
                tally.add(format!("WALK PANIC {what}"), seed);
            }
        }
        if began.elapsed() > Duration::from_secs(20) {
            tally.add("a walk took over 20 s", seed);
        }
    }
    let _ = (ActSet::NONE, ScriptWalk::None);
}

fn flipped(
    settings: &eq_client_core::qol::Settings,
    fix: eq_client_core::qol::Fix,
) -> eq_client_core::qol::Settings {
    let mut settings = settings.clone();
    settings.set(fix, !settings.on(fix));
    settings
}

/// `SECONDS`, `THREADS`, `FIRST` (seed), or `ONE` seed told in full.
#[test]
#[ignore = "local only"]
fn random_walkers() {
    let number = |name: &str, or: u64| {
        std::env::var(name)
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(or)
    };
    let tally = Tally::default();
    std::panic::set_hook(Box::new(|info| {
        LAST.with(|last| {
            let words = info
                .payload()
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| {
                    info.payload()
                        .downcast_ref::<&str>()
                        .map(|at| (*at).to_owned())
                })
                .unwrap_or_default();
            let place = info.location().map(ToString::to_string).unwrap_or_default();
            *last.borrow_mut() = format!("{place}: {words}");
        });
    }));
    let one = number("ONE", u64::MAX);
    let run = |seed: u64, loud: bool| {
        let began = Instant::now();
        if catch_unwind(AssertUnwindSafe(|| run_seed(seed, &tally, loud))).is_err() {
            let what = LAST.with(|last| last.borrow().clone());
            tally.add(format!("PANIC {what}"), seed);
        }
        if began.elapsed() > Duration::from_secs(30) {
            tally.add("a seed took over 30 s", seed);
        }
        tally.add("scenes", seed);
    };
    if one == u64::MAX {
        let (seconds, threads) = (number("SECONDS", 20), number("THREADS", 4));
        let next = AtomicU64::new(number("FIRST", 0));
        let until = Instant::now() + Duration::from_secs(seconds);
        std::thread::scope(|scope| {
            for _ in 0..threads {
                scope.spawn(|| {
                    while Instant::now() < until {
                        run(next.fetch_add(1, Ordering::Relaxed), false);
                    }
                });
            }
        });
    } else {
        run(one, true);
    }
    let _ = std::panic::take_hook();
    for (what, (count, first)) in tally.0.lock().unwrap().iter() {
        println!("{count:>8}  {what}  (first seed {first})");
    }
}
