//! LOCAL ONLY: random scenes and ways over them, looking for panics, endless
//! searches, places that aren't numbers and ways the walker can't go.
#![allow(clippy::all, clippy::pedantic)]
use super::leaps_tests::jump;
use super::scene_lab::{Dice, REACH, scene};
use super::{MeshNavigator, NavMesh, Settings};
use crate::movement::liquids::Boxes;
use crate::movement::{
    BodySphere, CollisionMesh, CollisionWorld, Ducked, HARMLESS_DROP, Ledges, Lift, Lifts, Liquid,
    MAX_GROUNDED_STEP, Navigator, PadLink, Passage, PathProgress, Planned, Route, RouteStep, Scope,
    SearchRequest, displacement, path,
};
use glam::{Vec2, Vec3};
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Default)]
struct Tally(Mutex<BTreeMap<String, (u64, u64)>>);
impl Tally {
    /// Counts `what`, and keeps the first seed it was seen with.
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

/// The length of a way over its places.
fn length(start: Vec3, points: &[Vec3]) -> f32 {
    std::iter::once(&start)
        .chain(points)
        .zip(points)
        .map(|(a, b)| a.distance(*b))
        .sum()
}

fn run_seed(seed: u64, tally: &Tally, loud: bool) {
    let list = std::env::var_os("LIST").is_some();
    let mut dice = Dice::new(seed);
    let scene = scene(&mut dice);
    if scene.ground.is_empty() {
        return;
    }
    let world = match CollisionWorld::new(scene.ground.iter().copied()) {
        Ok(world) => world,
        Err(why) => {
            tally.add(format!("no world: {why}"), seed);
            return;
        }
    };
    let mut world = world
        .with_ladders(scene.ladders.iter().cloned())
        .with_liquids(Boxes(
            scene
                .water
                .iter()
                .map(|&(low, high, lava)| {
                    (low, high, if lava { Liquid::Lava } else { Liquid::Water })
                })
                .collect(),
        ));
    let sizes = [[6.0; 3], [2.5, 4.0, 6.0], [3.0, 5.0, 9.0]][dice.below(3)];
    let mut settings = Settings {
        cell_size: 0.25,
        tile: [16.0, 48.0][dice.below(2)],
        ..Settings::sized(sizes)
    };
    if dice.one_in(3) {
        settings.steps_over = 1.0;
    }
    if dice.one_in(3) {
        settings = settings.with_room(|height| height * 0.8);
    }
    let began = Instant::now();
    let cancel = AtomicBool::new(false);
    let Some((mesh, report)) =
        NavMesh::build_in(&scene.ground, Some(&world), &settings, 1, &cancel)
    else {
        tally.add("no mesh", seed);
        return;
    };
    let took = began.elapsed();
    if took > Duration::from_secs(8) {
        tally.add(format!("slow mesh, {} s", took.as_secs() / 4 * 4), seed);
    }
    for refused in &report.refused {
        let reason: String = refused
            .reason
            .chars()
            .filter(|at| !at.is_ascii_digit())
            .collect();
        tally.add(format!("tile refused at {}: {reason}", refused.step), seed);
    }
    if report.refused_stretches > 0 {
        tally.add("a stretch refused for a panic", seed);
    }
    if loud {
        println!(
            "{} triangles, {report:?}, shift {}",
            scene.ground.len(),
            scene.shift
        );
    }
    let mesh = Arc::new(mesh);
    let height = sizes[2];
    let lifts: Vec<_> = scene
        .lifts
        .iter()
        .enumerate()
        .filter_map(|(at, (place, deck, travel))| {
            Some((
                Lift::new(100 + at as u8, *place, deck.clone(), *travel)?,
                Vec::new(),
            ))
        })
        .collect();
    let lifts = Arc::new(Lifts::find(&lifts, &mesh, &world, height, &cancel));
    let pads: Arc<[PadLink]> = scene
        .pads
        .iter()
        .filter_map(|(from, to)| world.pad_link(*from, *to + Vec3::Y * 3.0, 3.0))
        .collect();
    let mut leaves = Vec::new();
    for (id, leaf) in &scene.doors {
        if let Ok(leaf) = CollisionMesh::new(leaf.clone()) {
            leaves.push((*id, Arc::new(leaf)));
        }
    }
    for (at, (_, deck, _)) in scene.lifts.iter().enumerate() {
        if let Ok(deck) = CollisionMesh::new(deck.clone()) {
            leaves.push((100 + at as u8, Arc::new(deck)));
        }
    }
    world.set_door_obstacles(leaves);
    let navigator = MeshNavigator::new(Arc::clone(&mesh));
    for way in 0..12 {
        let mut spot = || {
            let corner = scene.ground[dice.below(scene.ground.len())][dice.below(3)];
            let near = match dice.below(4) {
                0 => Vec3::from_array(corner),
                1 => Vec3::from_array(corner) + dice.spot(2.0, -2.0, 6.0),
                _ => dice.spot(REACH, -8.0, 20.0) + scene.shift,
            };
            if dice.one_in(4) {
                near
            } else {
                world
                    .ground(near, 10.0, 60.0)
                    .map_or(near, |floor| near.with_y(floor))
            }
        };
        let (start, goal) = (spot(), spot());
        let request = SearchRequest {
            start,
            goal,
            reach: [0.5, 1.0, 5.0][dice.below(3)],
            goal_height: [None, Some(1.0)][dice.below(2)],
            height,
            ducks: dice.one_in(4).then_some(Ducked {
                height: height * 0.5,
                room: height * 0.8,
            }),
            body: if dice.one_in(3) {
                BodySphere::new(1.4, 3.0, 1.9)
            } else {
                None
            },
            doors: if dice.one_in(3) {
                Vec::new()
            } else {
                scene.doors.iter().map(|door| door.0).collect()
            },
            pads: Arc::clone(&pads),
            lifts: Arc::clone(&lifts),
            ledges: Ledges {
                down: [0.0, HARMLESS_DROP, 1000.0][dice.below(3)],
                up: [0.0, 4.0][dice.below(2)],
                ladders: dice.one_in(2),
                leap: dice.one_in(2).then(jump).flatten(),
            },
            swims: dice.one_in(2).then_some(100.0),
            scope: if dice.one_in(8) {
                Scope::Local
            } else {
                Scope::Whole
            },
        };
        let budget = [1, 16, 256, 4096][dice.below(4)];
        if loud {
            println!("way {way}: {request:?} budget {budget}");
        }
        let doing = format!("way {way}");
        let began = Instant::now();
        let mut search = navigator.search(request.clone());
        let mut rounds = 0_u64;
        let progress = loop {
            let at = Instant::now();
            let progress = search.advance(&world, budget);
            if at.elapsed() > Duration::from_secs(2) {
                tally.add("one advance took over 2 s", seed);
            }
            rounds += 1;
            if progress != PathProgress::Searching {
                break Some(progress);
            }
            if began.elapsed() > Duration::from_secs(60) {
                break None;
            }
        };
        let Some(progress) = progress else {
            tally.add(format!("{doing}: endless"), seed);
            if list {
                println!("WAY {seed} {way} endless");
            }
            continue;
        };
        let taken = began.elapsed();
        if taken > Duration::from_secs(5) {
            tally.add(format!("search over {} s", taken.as_secs() / 5 * 5), seed);
        }
        let (mut points, found) = match progress {
            PathProgress::Found(points) => (points, true),
            _ => (search.closest().unwrap_or_default(), false),
        };
        let passages = search.passages();
        if found {
            tally.add("ways found", seed);
        } else {
            tally.add("ways not found", seed);
        }
        if let Planned::Mesh {
            fallback: Some(why),
            ..
        } = search.planned()
        {
            let why: String = format!("{why:?}")
                .chars()
                .take_while(|at| at.is_alphanumeric())
                .collect();
            tally.add(format!("handed on: {why}"), seed);
        }
        if passages.len() != points.len() {
            tally.add(
                format!("{} places, {} passages", points.len(), passages.len()),
                seed,
            );
        }
        if !points.iter().all(|at| at.is_finite()) {
            tally.add("a place that is no number", seed);
        }
        let far = length(start, &points);
        let (mut refused, mut ended_at) = (0, "-");
        // Every plain leg has to be one the walker's own steps take.
        if found && request.body.is_none() {
            let low = request.low_height();
            let mut feet = start;
            for (at, (point, passage)) in points.iter().zip(&passages).enumerate() {
                if let Some(passage) = passage {
                    tally.add(
                        format!("  by {}", format!("{passage:?}").split('(').next().unwrap()),
                        seed,
                    );
                }
                let level = Vec2::new(point.x, point.z);
                let drops = feet.y - point.y > MAX_GROUNDED_STEP;
                if passage.is_none() && !drops && at > 0 {
                    let walked = path::walk(&world, feet, level, low);
                    let stands = walked.is_some_and(|end| {
                        Vec2::new(end.x, end.z).distance(level) < 1.0
                            && (end.y - point.y).abs() < 4.0
                    });
                    if !stands {
                        tally.add("a leg the walker's steps refuse", seed);
                        refused += 1;
                        if loud {
                            println!("  refused leg {at}: {feet} to {point}, walked {walked:?}");
                        }
                    } else {
                        tally.add("legs walked", seed);
                    }
                }
                feet = *point;
            }
            if points.last().is_some_and(|end| {
                Vec2::new(end.x - goal.x, end.z - goal.z).length() > request.reach + 1.5
            }) {
                tally.add("a found way that ends away from its goal", seed);
                if loud {
                    println!("  ends at {:?}, goal {goal}", points.last());
                }
            }
        }
        let count = points.len();
        points.clear();
        // Follow it as a walker does.
        if way % 3 == 0 {
            let mut route = Route::new(start, goal, request.reach, height)
                .with_ledges(request.ledges)
                .with_ducking(request.ducks)
                .with_doors(request.doors.clone())
                .with_pads(Arc::clone(&pads))
                .with_lifts(Arc::clone(&lifts))
                .with_navigator(Box::new(navigator.clone()));
            if let Some(breath) = request.swims {
                route = route.with_swimming(breath);
            }
            if request.goal_height.is_some() {
                route = route.with_exact_height();
            }
            let mut feet = start;
            let mut ended = "still on the way";
            let mut now = Duration::ZERO;
            for tick in 0..4_000 {
                now += Duration::from_millis(50);
                match route.next(&world, feet, goal, 1024, now) {
                    RouteStep::Searching => (),
                    RouteStep::Toward(to) => {
                        if !to.is_finite() {
                            ended = "heads for a place that is no number";
                            break;
                        }
                        let way = (to - feet).with_y(0.0);
                        let step = displacement(way.normalize_or_zero(), 25.0, 0.05)
                            .clamp_length_max(way.length());
                        feet = world.step(feet, step, height);
                        if !feet.is_finite() {
                            ended = "stands at a place that is no number";
                            break;
                        }
                        if let Some(floor) = world.ground(feet, 1.0, 200.0) {
                            feet.y = feet.y - (feet.y - floor).clamp(0.0, 2.0);
                        }
                    }
                    RouteStep::Arrived => {
                        ended = "arrived";
                        break;
                    }
                    RouteStep::Unreachable => {
                        ended = "unreachable";
                        break;
                    }
                    RouteStep::Stalled => {
                        ended = "stalled";
                        break;
                    }
                    RouteStep::OpenDoor(id) => {
                        if tick % 7 == 0 {
                            route.refused(id, feet, goal);
                        } else {
                            world = world.without_doors(&[id]);
                            route.reroute(&world, feet, goal, id);
                        }
                    }
                    RouteStep::Lift(_) | RouteStep::Bridge(_) => {
                        ended = "waits for a lift";
                        break;
                    }
                }
                let _ = (
                    route.remaining(),
                    route.distance_left(feet, goal),
                    route.climbing(),
                );
                let _ = (route.leaps(), route.stroke(&world, feet, goal), route.end());
            }
            tally.add(format!("walk: {ended}"), seed);
            ended_at = ended;
        }
        if list {
            println!(
                "WAY {seed} {way} {} places {count} length {far:.2} refused {refused} walk {ended_at}",
                if found { "found" } else { "none" },
            );
        }
        let _ = rounds;
    }
}

/// `SECONDS`, `THREADS`, `FIRST` (seed), or `ONE` seed told in full.
#[test]
#[ignore = "local only"]
fn random_routes() {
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
        if catch_unwind(AssertUnwindSafe(|| run_seed(seed, &tally, loud))).is_err() {
            let what = LAST.with(|last| last.borrow().clone());
            tally.add(format!("PANIC {what}"), seed);
        }
        tally.add("scenes", seed);
    };
    if one == u64::MAX {
        let (seconds, threads) = (number("SECONDS", 20), number("THREADS", 4));
        let next = AtomicU64::new(number("FIRST", 0));
        let until = Instant::now() + Duration::from_secs(seconds);
        let last = number("FIRST", 0).saturating_add(number("COUNT", u64::MAX));
        std::thread::scope(|scope| {
            for _ in 0..threads {
                scope.spawn(|| {
                    while Instant::now() < until {
                        let seed = next.fetch_add(1, Ordering::Relaxed);
                        if seed >= last {
                            break;
                        }
                        run(seed, false);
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
