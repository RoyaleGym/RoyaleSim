//! THE REPLAY-PARITY HARNESS on its committed sample: the harness invariants, and a
//! floor the engine already meets.
//!
//! THE SAMPLE is `fixtures/replay/sample.json`: live capture 20260920-003751 (seat B,
//! a scripted battle of single-card deploys), trimmed to its first 1440 ticks by
//! `tools/make_replay_fixture.py ... --until-tick 1440`. The trim is that wide because
//! the walks the sample exists for are a PRINCE (tick 172: a 1.9-tile walk, the charge
//! onset at 2.5 tiles, the tower hits) and a GIANT (tick 1329, the stomp walker), and
//! no capture of that series deploys a Giant inside its first 600 ticks; the trim
//! stops before the Ram Rider at 1442, which the loader refused when the sample was
//! cut (its attached rider loads since; the sample is kept as cut). Also on the board: a Dark Prince, three cycled Skeletons behind the
//! king tower, a Battle Ram with its two death-spawned Barbarians, a Musketeer.
//!
//! WHAT IS GATED
//!   invariants   every deploy is issued on the tick before its recorded tick and the
//!                engine's units exist ON that tick (plant: replay_deploys_one_tick_
//!                late); the matching is one-to-one on both sides; the score counters
//!                are consistent (nested tolerances, parts summing to the total, the
//!                per-card rows summing to the battle); the group pairing keeps a
//!                spawner's extra wave from shifting its death spawn (synthetic); a
//!                scenario troop row is played at its RAW tap under the tile-centre snap
//!                (plant: replay_plays_the_snapped_tap); a
//!                Clone's copy is rooted as "Clone", the card the recording names every
//!                copy by (plant: replay_roots_a_copy_as_its_unit), and a Skeleton King's soul as
//!                its King (plant: replay_roots_a_soul_as_clone), and the Evo Goblin Barrel's decoy
//!                dummies as the Goblin Barrel (plant: replay_decoy_unrooted); a truth entity with
//!                no hitpoints (a visual dummy) takes no pair (plant: replay_pairs_a_dummy); a hero's display twin
//!                (role "display") is neither paired nor scored (plant: replay_scores_display_twins).
//!   the shield   a fixture without a shield column scores the shield axis ABSENT (null, not 0; plant:
//!                replay_shield_absent_reads_zero); a column on the sample's Dark Prince is its own axis: the
//!                score, the per-card rows, the pairs and the first divergence do not move (plants:
//!                replay_shield_scored_into_hp, replay_shield_sets_first_divergence), a null frame is unread,
//!                not scored (plant: replay_shield_unread_scored), one frame off by one is one miss and the
//!                shield first divergence, and an all-zero column is scored; a column that does not decode to
//!                its frames, or one without its max_shield, is refused.
//!   the floor    the ISOLATED-WALK unit-ticks within WALK_TIGHT_NATIVE (20 native:
//!                a unit walking at a tower with full hp, bit-exact) -- measured at
//!                100 % for the Prince (92 frames, charge included),
//!                the Giant (79), the Dark Prince (119) and the Battle Ram (98, once
//!                the maker's first-step rule put its spawn at 936, not 937) -- the
//!                first three pinned at 95 %, the Battle Ram at 98 bit-exact FRAMES
//!                since combat.KAMIKAZE_DEATH put its two death-spawned Barbarians
//!                into the same root-card row (118 walk
//!                frames now; their own walk off the death point is a different
//!                mechanic and would otherwise dilute a percentage floor).
//!                WHAT THE FLOOR SEES: one tick of lag in the deploy
//!                timing (the plant: 37-120 native on every walking frame, red on all
//!                four rows), a step-law or charge-onset error of one native unit
//!                per tick after ~20 frames, a spawn point off by a subtile. WHAT IT
//!                CANNOT SEE: anything after the first contact (the rows stop at the
//!                tower), the formation layout -- the three cycled Skeletons walk 0 %
//!                within 20 and 24 % within 250 because the engine lays a 3-unit
//!                formation out differently and the maker places the group at the
//!                tap tile (the formation gap); that row is deliberately NOT
//!                pinned, so the gate never discriminates on a formation artefact.
//!                The 0 % and 24 % were read under placement.TROOP_TOWER_TAPS =
//!                closed_block, and the tap, not the layout, was most of the gap: the
//!                group is tapped on the own king's tile (own (8500, 1500)), which the
//!                shipped arm moves to own (8500, 500), the point the recording's three
//!                stand around. Since that arm ships, the sample's own Skeletons walk
//!                765 of 765 isolated ticks within 20 and within 250 (printed by
//!                the_engine_meets_the_isolated_walk_floor_on_the_sample), and the
//!                sample has no first divergence at the shipped values.
//!
//! NOT gated: the parity numbers themselves. Those are the corpus report's
//! (`cargo run --example replay_parity -- --all`), and they are expected to move.
#![allow(unexpected_cfgs)]

#[path = "../examples/replay_parity/harness.rs"]
mod harness;
mod common;

use harness::*;
use royalesim::fixed::Vec2;
use std::collections::BTreeSet;

const SAMPLE: &str = include_str!("fixtures/replay/sample.json");

fn sample() -> Fixture {
    Fixture::from_str(SAMPLE).expect("sample fixture parses")
}

/// The register is generated and gitignored (tools/mechanic_register.py); without it
/// the families are empty and nothing here reads them.
fn register() -> std::collections::BTreeMap<String, Vec<String>> {
    load_register_or_empty(&register_path()).0
}

fn play(f: &Fixture) -> Report {
    replay(f, &common::cards(), &register(), &Options::default()).expect("the sample replays")
}

#[test]
fn the_sample_is_the_documented_battle_and_playable() {
    let f = sample();
    assert_eq!(f.capture, "20260920-003751-B");
    assert_eq!(f.frame.blue_native_side, 0);
    assert_eq!(f.frame.transform, "identity");
    assert!(f.playable, "{:?}", f.unplayable_reasons);
    assert_eq!(f.last_tick(), 1440);
    let cards: BTreeSet<&str> = f.deploys.iter().filter_map(|d| d.card.as_deref()).collect();
    for want in ["Prince", "Giant", "DarkPrince", "Skeletons", "BattleRam", "Musketeer"] {
        assert!(cards.contains(want), "the sample has no {want} deploy: {cards:?}");
    }
    assert!(playability(&f, &common::cards()).is_ok());
    let r = play(&f);
    assert!(r.playable);
    assert!(r.prefix_until.is_none());
    assert_eq!(r.deploys.len(), f.deploys.len());
    assert!(r.deploys.iter().all(|d| d.result.is_ok()), "{:?}", r.deploys);
}

#[test]
fn every_deploy_is_issued_the_tick_before_and_its_units_exist_on_the_recorded_tick() {
    let f = sample();
    let r = play(&f);
    for d in &f.deploys {
        let issued = r.deploys.iter().find(|i| i.tick == d.tick && i.side == d.side && Some(&i.card) == d.card.as_ref()).unwrap_or_else(|| panic!("deploy {d:?} not issued"));
        assert_eq!(issued.issued_at + 1, d.tick, "{} at {}: spawn_unit must be called on the tick before (module doc)", issued.card, d.tick);
        if d.kind == "spell" {
            continue;
        }
        // the truth entities of this group, and their sim partners, all first seen on d.tick
        let pairs: Vec<&Pair> = r.pairs.iter().filter(|p| d.keys.contains(&p.truth_key)).collect();
        assert_eq!(pairs.len(), d.count as usize, "{} at {}: {} of {} units matched", issued.card, d.tick, pairs.len(), d.count);
        for p in pairs {
            // the recording's first FRAME of the group is at or after the spawn tick
            // (the captures miss frames; the maker recovers the spawn tick from the
            // deploy-end transition)
            assert_eq!(Some(p.truth_first_tick), d.first_seen, "truth key {} first seen at {}, deploy says {:?}", p.truth_key, p.truth_first_tick, d.first_seen);
            // The frame gap bounds the spawn only for a group the capture showed on time. A group
            // it showed LATE (tools/make_replay_fixture.py `shown_late_spawn`, whose tick_evidence
            // says "deploy-end transition; the capture shows") spawned more ticks before its
            // first frame than the gap: 3, 8 and 1 ticks with gaps of 1, 2 and 1 on the corpus.
            let shown_late = d.tick_evidence.as_deref().is_some_and(|e| e.contains("deploy-end transition; the capture shows"));
            assert!(p.truth_first_tick >= d.tick && (shown_late || p.truth_first_tick < d.tick + d.first_seen_gap.max(1)), "{d:?} vs first seen {}", p.truth_first_tick);
            assert_eq!(p.sim_first_tick, d.tick, "{} (truth key {}): the engine's unit exists from tick {}, the recording's from {}", p.root, p.truth_key, p.sim_first_tick, d.tick);
        }
    }
}

#[test]
fn the_matching_is_one_to_one_on_both_sides() {
    let r = play(&sample());
    let truth_keys: BTreeSet<i64> = r.pairs.iter().map(|p| p.truth_key).collect();
    assert_eq!(truth_keys.len(), r.pairs.len(), "a truth entity is paired twice");
    let sim_ids: BTreeSet<(u32, u32)> = r.pairs.iter().map(|p| (p.sim_index, p.sim_generation)).collect();
    assert_eq!(sim_ids.len(), r.pairs.len(), "a sim entity is paired twice");
    assert_eq!(r.pairs.len() + r.unmatched_truth.len(), r.truth_entities);
    assert_eq!(r.pairs.len() + r.unmatched_sim.len(), r.sim_entities);
    for (key, _) in &r.unmatched_truth {
        assert!(!truth_keys.contains(key), "truth key {key} both paired and unmatched");
    }
    // every pair is the same side and root card on both ends
    for p in &r.pairs {
        assert!(!p.root.is_empty());
        assert!(p.root_how != "unrooted", "{p:?}");
    }
    // the sample: the six towers, the six deploys' units and the two Barbarians
    assert_eq!(r.truth_entities, 19 - 3, "19 entities in the capture, the Ram Rider's two and its rider's Skeletons trimmed");
    assert_eq!(r.unmatched_truth.len(), 0, "{:?}", r.unmatched_truth);
    assert_eq!(r.unmatched_sim.len(), 0, "{:?}", r.unmatched_sim);
    let barbarians: Vec<&Pair> = r.pairs.iter().filter(|p| p.sim_card == "Barbarian").collect();
    assert_eq!(barbarians.len(), 2);
    assert!(barbarians.iter().all(|p| p.root == "BattleRam" && p.root_how == "death-spawn"), "{barbarians:?}");
    // the Barbarians pair inside PAIR_WINDOW_TICKS. This used to assert they appeared LATER in
    // the engine than in the recording, because its death spawns materialised in the next
    // tick's Spawn phase; under spawner.RELEASE_TIMING = end_of_event_phase (2026-09-24) they
    // appear on the recording's own tick, 1153 on both. The exact tick is emergent -- it moves
    // with anything that moves the ram's death -- so it is not pinned here; the window is.
    for p in &barbarians {
        assert!(p.sim_first_tick.abs_diff(p.truth_first_tick) <= PAIR_WINDOW_TICKS, "{p:?}");
    }
}

#[test]
fn group_pairing_prefers_the_same_size_inside_the_window_and_leaves_an_extra_wave_unmatched() {
    // one (side, root): a Tombstone's truth waves of 2 at 100 and 170 and its death
    // spawn of 4 at 200; the engine's waves 2 ticks late, an EXTRA wave at 205 (its
    // Tombstone lived longer) and its death spawn of 4 at 240
    let p = |x: i32, y: i32| Vec2::new(x * 18, y * 18);
    let truth: Vec<(u32, Vec<Option<Vec2>>)> = vec![
        (100, vec![Some(p(1000, 1000)), Some(p(1400, 1000))]),
        (170, vec![Some(p(1000, 1000)), Some(p(1400, 1000))]),
        (200, vec![Some(p(800, 800)), Some(p(1200, 800)), Some(p(800, 1200)), Some(p(1200, 1200))]),
    ];
    let sim: Vec<(u32, Vec<Vec2>)> = vec![
        (102, vec![p(1400, 1000), p(1000, 1000)]),
        (172, vec![p(1400, 1000), p(1000, 1000)]),
        (205, vec![p(1000, 1000), p(1400, 1000)]),
        (240, vec![p(1200, 1200), p(800, 800), p(1200, 800), p(800, 1200)]),
    ];
    let pairs = pair_groups(&truth, &sim, PAIR_WINDOW_TICKS);
    assert_eq!(pairs.len(), 8, "{pairs:?}");
    // waves with waves, nearest in position inside each
    assert!(pairs.contains(&(0, 0, 0, 1)) && pairs.contains(&(0, 1, 0, 0)), "{pairs:?}");
    assert!(pairs.contains(&(1, 0, 1, 1)) && pairs.contains(&(1, 1, 1, 0)), "{pairs:?}");
    // the death spawn of 4 with the sim's 4 at 240 (same size), not with the extra
    // wave of 2 at 205 (nearer in time) -- order-of-appearance pairing took the wave
    for (gi, _, pi, _) in &pairs {
        if *gi == 2 {
            assert_eq!(*pi, 3, "{pairs:?}");
        }
    }
    assert!(pairs.contains(&(2, 0, 3, 1)) && pairs.contains(&(2, 3, 3, 0)), "{pairs:?}");
    assert!(!pairs.iter().any(|(_, _, pi, _)| *pi == 2), "the extra wave stays unmatched: {pairs:?}");
    // outside the window nothing pairs
    let far: Vec<(u32, Vec<Vec2>)> = vec![(100 + PAIR_WINDOW_TICKS + 1, vec![p(1000, 1000), p(1400, 1000)])];
    assert!(pair_groups(&truth[..1], &far, PAIR_WINDOW_TICKS).is_empty());
    // a sim pool of another size still fills a group when it is all there is
    let short: Vec<(u32, Vec<Vec2>)> = vec![(203, vec![p(800, 800), p(1200, 1200)])];
    let got = pair_groups(&truth[2..], &short, PAIR_WINDOW_TICKS);
    assert_eq!(got.len(), 2, "{got:?}");
    assert!(got.contains(&(0, 0, 0, 0)) && got.contains(&(0, 3, 0, 1)), "{got:?}");
}

/// A CENSUS NAMES THE TABLE IT LOADED (cards.CARD_TABLE): its stamp is the hash of that table's own file and its
/// file is named for it, so tools/make_replay_fixture.py `--table` reads a census of the card file it reads.
#[test]
fn a_census_names_the_table_it_loaded() {
    use royalesim::card::{CardDb, CARDS_160402017_FILE};
    use royalesim::state::CardTable;
    let old = CardDb::load_table(CardTable::Client15535).expect("the 15.535.29 table");
    let new = CardDb::load_table(CardTable::Client160402017).expect("the 160402017 table");
    assert_eq!((table_file(&old), census_file(&old)), ("cards.json", "card_census.json".to_string()));
    assert_eq!((table_file(&new), census_file(&new)), (CARDS_160402017_FILE, "card_census-160402017-20261006.json".to_string()));
    let file = format!("{}/data/derived/{CARDS_160402017_FILE}", repo_root());
    let want = fnv1a64(&std::fs::read(&file).expect("the 160402017 table on disk"));
    assert_eq!(census(&new).cards_json_fnv1a64.as_deref(), Some(want.as_str()), "the census stamps the table it loaded");
    assert_eq!(census(&old).cards_json_fnv1a64, cards_json_hash().ok(), "the 15.535.29 census stamps cards.json, as before");
    let oct19 = CardDb::load_table(CardTable::Client160402017Oct19).expect("the 2026-10-19 table");
    assert_eq!(
        (table_file(&oct19), census_file(&oct19)),
        (royalesim::card::CARDS_160402017_20261019_FILE, "card_census-160402017-20261019.json".to_string())
    );
    let nov03 = CardDb::load_table(CardTable::Client160635007Nov03).expect("the 16.635 table");
    assert_eq!(
        (table_file(&nov03), census_file(&nov03)),
        (royalesim::card::CARDS_160635007_20261103_FILE, "card_census-160635007-20261103.json".to_string())
    );
}

#[test]
fn the_cards_json_hash_is_fnv1a64_and_the_fixture_carries_the_engine_s() {
    // known answers (FNV-1a 64): "" and "a"
    assert_eq!(fnv1a64(b""), "cbf29ce484222325");
    assert_eq!(fnv1a64(b"a"), "af63dc4c8601ec8c");
    let f = sample();
    let mine = cards_json_hash().expect("data/derived/cards.json on disk");
    assert_eq!(mine.len(), 16);
    // the sample was made from this tree's cards.json; a mismatch is a NOTE, not a refusal
    let r = play(&f);
    assert_eq!(r.cards_json_engine.as_deref(), Some(mine.as_str()));
    assert!(f.cards_json_fnv1a64.is_some(), "the maker writes cards_json_fnv1a64");
    if f.cards_json_fnv1a64.as_deref() == Some(mine.as_str()) {
        assert!(r.notes.is_empty(), "{:?}", r.notes);
    } else {
        assert!(r.notes.iter().any(|n| n.contains("cards.json")), "{:?}", r.notes);
        assert!(r.playable);
    }
}

#[test]
fn the_score_counters_are_consistent() {
    let r = play(&sample());
    r.score.consistent().expect("battle score");
    let mut sum = Score::default();
    for (card, sc) in &r.per_card {
        sc.consistent().unwrap_or_else(|e| panic!("{card}: {e}"));
        sum.add(sc);
    }
    assert_eq!(sum, r.score, "the per-card rows must sum to the battle");
    assert!(r.score.unit_ticks > 0);
    // a matched pair alive on both sides on every scored frame is one unit-tick per
    // frame: the towers that never fell are on every frame
    let frames = sample().truth.unwrap().ticks.len() as u64;
    let king = &r.per_card["KingTower"];
    assert_eq!(king.unit_ticks, 2 * frames, "two kings on every frame");
    assert_eq!(king.both_alive, king.unit_ticks);
    // THE FIRST DIVERGENCE is the earliest unit-tick beyond the tolerance or an alive mismatch, so nothing before it
    // may be one. At the shipped values the engine follows the client through the whole sample, since
    // placement.TROOP_TOWER_TAPS = client16402_half_open_relocate lays the own-king Skeletons where the client does:
    // there is none. Under the key's old arm, closed_block, those Skeletons spawn off, and the divergence's own
    // invariants are checked on that run.
    assert!(r.first_divergence.is_none(), "at the shipped values the sample diverges: {:?}", r.first_divergence);
    let mut opts = Options::default();
    opts.calibration_overrides.insert("placement.TROOP_TOWER_TAPS".to_string(), "\"closed_block\"".to_string());
    // Without the maker's members_tile: under closed_block the engine keeps the tap, so the harness would lay the Skeletons
    // on the client's tile and the old arm's placement would go untested (`members_point`).
    let mut bare = sample();
    for d in &mut bare.deploys {
        d.members_tile = None;
    }
    let old = replay(&bare, &common::cards(), &register(), &opts).expect("the sample replays under closed_block");
    let d = old.first_divergence.as_ref().expect("under closed_block the own-king Skeletons spawn where the client's do not");
    assert!(d.tick > 0 && d.tick <= old.last_tick);
    assert!(["walking", "contact", "spawn", "death", "attack-timing", "knockback", "status"].contains(&d.cause.as_str()), "{}", d.cause);
    assert!(d.onset_tick <= d.tick);
}

#[test]
fn the_engine_meets_the_isolated_walk_floor_on_the_sample() {
    let r = play(&sample());
    for (card, sc) in &r.per_card {
        eprintln!("{card}: isolated walk {} ticks, within 250 on {}, within {WALK_TIGHT_NATIVE} on {}", sc.walk_ticks, sc.walk_within[0], sc.walk_tight);
    }
    // at least `min_tight` of the row's isolated-walk frames are bit-exact: the form
    // to use when the row carries more than one entity (below)
    let floor_tight_count = |card: &str, min_tight: u64, min_ticks: u64| {
        let sc = r.per_card.get(card).unwrap_or_else(|| panic!("no {card} row"));
        assert!(sc.walk_ticks >= min_ticks, "{card}: only {} isolated-walk ticks (want >= {min_ticks})", sc.walk_ticks);
        assert!(sc.walk_tight >= min_tight, "{card}: only {} of {} isolated-walk ticks within {WALK_TIGHT_NATIVE} native, floor {min_tight}", sc.walk_tight, sc.walk_ticks);
    };
    let floor = |card: &str, min_permille: u64, min_ticks: u64| {
        let sc = r.per_card.get(card).unwrap_or_else(|| panic!("no {card} row"));
        assert!(sc.walk_ticks >= min_ticks, "{card}: only {} isolated-walk ticks (want >= {min_ticks})", sc.walk_ticks);
        let pm = Score::permille(sc.walk_tight, sc.walk_ticks);
        assert!(pm >= min_permille, "{card}: isolated walk within {WALK_TIGHT_NATIVE} native on {pm} permille of {} ticks, floor {min_permille}", sc.walk_ticks);
    };
    // measured (bit-exact, error 0 on every frame): Prince 92 / 92, Giant
    // 79 / 79, Dark Prince 119 / 119 (module doc). The floor is 980 permille -- at
    // 1000 achieved, 980 leaves exactly one frame of slack on the shortest row
    // (Giant, 79 ticks: 78 of 79 is 987 permille and passes, 77 is 974 and does not).
    floor("Prince", 980, 80);
    floor("Giant", 980, 60);
    floor("DarkPrince", 980, 100);
    // THE BATTLE RAM ROW IS NO LONGER THE RAM ALONE (combat.KAMIKAZE_DEATH):
    // the engine now breaks the Ram on its hit, so the row -- keyed by the ROOT card --
    // carries its two death-spawned Barbarians' walk as well (118 isolated-walk frames,
    // was 98). The Ram's own 98 are still bit-exact and that is what this floor pins;
    // the Barbarians' own walk off the death point is the death-spawn / contact work,
    // not this row's, and is left to the corpus numbers (module doc). The floor is
    // 99 of the 100 the sample achieves: the ram's own 98 stay pinned and one of
    // its two Barbarians' frames is pinned with them, which
    // leaves the other free for the death-spawn timing work that is still open.
    floor_tight_count("BattleRam", 99, 98);
    // the formation row is measured, printed and NOT pinned (module doc)
    let sk = &r.per_card["Skeletons"];
    assert!(sk.walk_ticks >= 500, "the three cycled Skeletons walk {} isolated ticks", sk.walk_ticks);
    // the deploy-phase frames are counted apart and are stationary matches on the
    // single-unit deploys (DeployTime 1000 ms = 19 frames after the spawn frame,
    // fewer where the capture missed some)
    for card in ["Prince", "Giant", "DarkPrince", "Musketeer"] {
        let sc = &r.per_card[card];
        assert!(sc.deploy_ticks >= 9 && sc.deploy_ticks <= 20, "{card}: {} deploy-phase frames", sc.deploy_ticks);
        assert_eq!(sc.deploy_within[0], sc.deploy_ticks, "{card}: a deploying unit stands on its spawn point in both");
    }
}

#[test]
fn a_prefix_play_stops_before_the_first_unloadable_deploy() {
    // the sample with a deploy the engine refuses appended after tick 1000: a card name no
    // table carries, so no card becoming loadable can take this test's subject away
    let mut f = sample();
    let mut bogus = f.deploys[0].clone();
    bogus.tick = 1000;
    bogus.card = Some("NoSuchCard".into());
    bogus.keys = Vec::new();
    bogus.count = 1;
    f.deploys.push(bogus);
    let db = common::cards();
    let why = playability(&f, &db).expect_err("NoSuchCard is not loadable");
    assert!(why.iter().any(|u| u.why.starts_with("NoSuchCard: ") && u.cut == Some(1000)), "{why:?}");
    assert_eq!(prefix_cut(&f, &why), Some(1000));
    let register = register();
    let full = replay(&f, &db, &register, &Options::default()).unwrap();
    assert!(!full.playable);
    let pre = replay(&f, &db, &register, &Options { prefix: true, ..Options::default() }).unwrap();
    assert!(pre.playable);
    assert_eq!(pre.prefix_until, Some(1000));
    assert!(pre.last_tick < 1000);
    assert!(pre.deploys.iter().all(|d| d.tick < 1000), "{:?}", pre.deploys);
    // and a structural reason is never prefixed
    let mut g = sample();
    g.unplayable_reasons.push("capture starts mid-battle: first frame is tick 5 with 1 non-tower entities on the board".into());
    let why = playability(&g, &db).expect_err("structural");
    assert_eq!(prefix_cut(&g, &why), None);
}

/// Item 305: a deploy the fixture maker could not measure cuts the battle at its tick, as an unloadable card does; a
/// rejected command, a level the capture did not apply and a mid-battle start still leave the fixture unplayed.
#[test]
fn a_prefix_play_stops_before_a_deploy_the_maker_could_not_measure() {
    assert_eq!(unmeasured_deploy_tick("Log at tick 3501: the spell measured nothing"), Some(3501));
    assert_eq!(unmeasured_deploy_tick("Skeletons at tick 3471 (base) was accepted but no unit of it ever appeared"), Some(3471));
    assert_eq!(unmeasured_deploy_tick("PrinceBuff at tick 218 was accepted but no unit of it ever appeared: the fixture holds nothing of the card"), Some(218));
    assert_eq!(unmeasured_deploy_tick("RoyalRecruits at tick 101: native_command_rejected"), None);
    assert_eq!(unmeasured_deploy_tick("Elixir Collector at tick 300: card_not_in_hand"), None);
    assert_eq!(unmeasured_deploy_tick("capture starts mid-battle: first frame is tick 5 with 1 non-tower entities on the board"), None);
    let db = common::cards();
    let mut f = sample();
    f.unplayable_reasons.push("Log at tick 1000: the spell measured nothing".into());
    let why = playability(&f, &db).expect_err("an unmeasured spell");
    assert_eq!(prefix_cut(&f, &why), Some(1000));
    let pre = replay(&f, &db, &register(), &Options { prefix: true, ..Options::default() }).unwrap();
    assert!(pre.playable);
    assert_eq!(pre.prefix_until, Some(1000));
    assert!(pre.last_tick < 1000);
    // with a structural reason beside it, nothing is played
    f.unplayable_reasons.push("capture starts mid-battle: first frame is tick 5 with 1 non-tower entities on the board".into());
    let why = playability(&f, &db).expect_err("structural");
    assert_eq!(prefix_cut(&f, &why), None);
}

#[test]
fn the_replay_is_deterministic() {
    let f = sample();
    let a = play(&f);
    let b = play(&f);
    assert_eq!(a.score, b.score);
    assert_eq!(serde_json::to_string(&a.first_divergence).unwrap(), serde_json::to_string(&b.first_divergence).unwrap());
    assert_eq!(a.pairs.len(), b.pairs.len());
    // the shield axis too, on a fixture that carries it (an all-zero column on the Dark Prince is scored)
    let n = f.truth.as_ref().expect("the truth").entities.iter().find(|e| e.key == 8).expect("the Dark Prince").n;
    let g = with_shield(&vec![Some(0); n], 1);
    let (a, b) = (play(&g), play(&g));
    assert!(a.shield.as_ref().is_some_and(|s| s.shield_ticks > 0), "{:?}", a.shield);
    assert_eq!((&a.shield, &a.shield_per_card), (&b.shield, &b.shield_per_card));
    assert_eq!(serde_json::to_string(&a.shield_first_divergence).unwrap(), serde_json::to_string(&b.shield_first_divergence).unwrap());
}

// -- THE SHIELD AXIS (the maker's A SHIELD; harness `ShieldScore`): its own counters and first divergence, never hp.

/// The sample's Dark Prince (truth key 8) given a shield column: one value per frame of its run (None: null) and its
/// full shield `max`.
fn with_shield(values: &[Option<i64>], max: i32) -> Fixture {
    let mut f = sample();
    let e = f.truth.as_mut().expect("the truth").entities.iter_mut().find(|e| e.key == 8).expect("the Dark Prince");
    assert_eq!(values.len(), e.n, "one value per frame of its run");
    let mut col: Vec<serde_json::Value> = Vec::new();
    for v in values {
        let v = v.map_or(serde_json::Value::Null, serde_json::Value::from);
        match col.len() {
            l if l >= 2 && col[l - 2] == v => col[l - 1] = serde_json::Value::from(col[l - 1].as_u64().unwrap() + 1),
            _ => col.extend([v, serde_json::Value::from(1u64)]),
        }
    }
    e.max_shield = Some(max);
    e.shield = Some(col);
    f
}

fn traced(f: &Fixture) -> Report {
    replay(f, &common::cards(), &register(), &Options { trace: true, ..Options::default() }).expect("the sample replays")
}

#[test]
fn a_fixture_without_a_shield_column_scores_the_shield_axis_absent() {
    let r = play(&sample());
    assert!(r.shield.is_none() && r.shield_first_divergence.is_none() && r.shield_per_card.is_empty(), "{:?}", r.shield);
    let v = serde_json::to_value(&r).expect("the report serializes");
    assert!(v.get("shield").is_some_and(|s| s.is_null()), "absent is null, not 0: {:?}", v.get("shield"));
    assert!(render_fixture_markdown(&r).contains("shield: absent"));
}

#[test]
fn a_shield_column_is_its_own_axis_and_moves_no_other_number() {
    let base = play(&sample());
    let truth = sample().truth.expect("the truth");
    let e = truth.entities.iter().find(|e| e.key == 8).expect("the Dark Prince").clone();
    let same = |r: &Report, what: &str| {
        assert_eq!(r.score, base.score, "{what}: the score");
        assert_eq!(r.score_no_towers, base.score_no_towers, "{what}: the score without towers");
        assert_eq!(r.per_card, base.per_card, "{what}: the per-card scores");
        assert_eq!(serde_json::to_string(&r.first_divergence).unwrap(), serde_json::to_string(&base.first_divergence).unwrap(), "{what}: the first divergence");
        assert_eq!(r.pairs.len(), base.pairs.len(), "{what}: the pairs");
    };
    // (b) an all-null column: present, nothing scored, every both-alive frame unread; the engine's shield read off the trace
    let r = traced(&with_shield(&vec![None; e.n], 1));
    same(&r, "all null");
    let s = r.shield.clone().expect("a column makes the axis present");
    assert_eq!(s.shield_ticks, 0, "a null frame is unread, not scored");
    assert!(s.shield_unread > 0);
    let rows: std::collections::BTreeMap<u32, (bool, i32)> = r
        .trace
        .iter()
        .filter(|row| row.key == 8)
        .filter_map(|row| row.sim_shield.map(|v| (row.tick, (row.truth.is_some() && row.sim.is_some(), v))))
        .collect();
    let engine: Vec<Option<i64>> = (0..e.n).map(|i| rows.get(&truth.ticks[e.t0 + i]).map(|(_, v)| *v as i64)).collect();
    assert!(engine.iter().flatten().any(|v| *v > 0), "the scene drifted: the engine's Dark Prince carries no shield");
    let full = engine.iter().flatten().copied().max().unwrap() as i32;
    // (c) the engine's own values: every scored frame exact, no shield divergence
    let r = play(&with_shield(&engine, full));
    same(&r, "the engine's values");
    let s = r.shield.clone().expect("present");
    assert!(s.shield_ticks > 0 && s.shield_match == s.shield_ticks, "{s:?}");
    assert!(r.shield_first_divergence.is_none());
    // (d) one both-alive frame off by one: one miss, and the shield first divergence on that frame
    let i = (0..e.n).find(|i| rows.get(&truth.ticks[e.t0 + i]).is_some_and(|(both, _)| *both)).expect("a both-alive frame");
    let mut off = engine.clone();
    off[i] = off[i].map(|v| v + 1);
    let r = play(&with_shield(&off, full));
    same(&r, "one frame off");
    let s = r.shield.clone().expect("present");
    assert_eq!(s.shield_match, s.shield_ticks - 1);
    let d = r.shield_first_divergence.as_ref().expect("a shield divergence");
    assert_eq!((d.tick, d.truth_key), (truth.ticks[e.t0 + i], 8));
    s.consistent().expect("the shield counters");
    let mut sum = ShieldScore::default();
    for c in r.shield_per_card.values() {
        c.consistent().expect("a card's shield counters");
        sum.add(c);
    }
    assert_eq!(sum, s, "the per-card shield rows sum to the battle's");
    assert!(render_fixture_markdown(&r).contains("first shield divergence"));
    // (e) all zeros: present and scored, 0 is not absent
    let r = play(&with_shield(&vec![Some(0); e.n], full));
    same(&r, "all zeros");
    let s = r.shield.clone().expect("present");
    assert!(s.shield_ticks > 0 && s.shield_match < s.shield_ticks, "{s:?}");
}

#[test]
fn a_shield_column_that_does_not_decode_to_its_frames_is_refused() {
    let mut f = sample();
    let e = f.truth.as_mut().expect("the truth").entities.iter_mut().find(|e| e.key == 8).expect("the Dark Prince");
    let n = e.n as u64;
    e.max_shield = Some(300);
    e.shield = Some(vec![serde_json::Value::from(300), serde_json::Value::from(n + 1)]);
    let err = replay(&f, &common::cards(), &register(), &Options::default()).expect_err("refused");
    assert!(err.contains("decodes to"), "{err}");
    let mut g = sample();
    let e = g.truth.as_mut().expect("the truth").entities.iter_mut().find(|e| e.key == 8).expect("the Dark Prince");
    e.shield = Some(vec![serde_json::Value::from(300), serde_json::Value::from(n)]);
    let err = replay(&g, &common::cards(), &register(), &Options::default()).expect_err("refused");
    assert!(err.contains("max_shield"), "{err}");
}

#[test]
fn a_calibration_override_reaches_the_battle_config_names_itself_and_refuses_a_key_the_ledger_lacks() {
    // replay_parity --calibration-override section.KEY=JSON: the corpus judges a candidate
    // like for like without a ledger edit. The same hook as the binding's
    // calibration_overrides (Calib::shipped_with_overrides), so the two cannot part.
    let f = sample();
    let shipped = royalesim::state::Calib::shipped().king_activate_time_ms;
    let want = shipped + 250;
    let mut ov = std::collections::BTreeMap::new();
    ov.insert("match.KING_ACTIVATE_TIME_MS".to_string(), want.to_string());
    let (cfg, notes) = config_for_with(&f, common::cards(), None, &ov).expect("an override of a real key loads");
    assert_eq!(cfg.calib.king_activate_time_ms, want, "the override did not reach the config");
    assert!(notes.iter().any(|n| n == &format!("calibration override match.KING_ACTIVATE_TIME_MS = {want}")), "the run does not name its override: {notes:?}");
    let (plain, plain_notes) = config_for_with(&f, common::cards(), None, &std::collections::BTreeMap::new()).unwrap();
    assert_eq!(plain.calib.king_activate_time_ms, shipped, "no override, the shipped value");
    assert!(!plain_notes.iter().any(|n| n.starts_with("calibration override")));
    let mut bad = std::collections::BTreeMap::new();
    bad.insert("match.NOT_A_KEY".to_string(), "1".to_string());
    let err = config_for_with(&f, common::cards(), None, &bad).expect_err("an override cannot add a key");
    assert!(err.contains("not a key in the ledger"), "{err}");
}

#[test]
fn a_runs_overrides_are_in_its_notes_and_its_own_field_not_among_the_level_deviations() {
    let f = sample();
    let mut opts = Options::default();
    let want = royalesim::state::Calib::shipped().king_activate_time_ms + 250;
    opts.calibration_overrides.insert("match.KING_ACTIVATE_TIME_MS".to_string(), want.to_string());
    let r = replay(&f, &common::cards(), &register(), &opts).expect("the sample replays under an override");
    assert_eq!(r.calibration_overrides.get("match.KING_ACTIVATE_TIME_MS"), Some(&want.to_string()), "the report does not carry the run's override");
    assert!(r.notes.iter().any(|n| n.starts_with("calibration override match.KING_ACTIVATE_TIME_MS")), "the notes do not name the override: {:?}", r.notes);
    assert!(!r.level_deviations.iter().any(|n| n.contains("calibration override")), "an override is filed as a level deviation");
    assert!(play(&f).calibration_overrides.is_empty(), "the shipped run names no override");
}

/// A scenario deploy seen only as its members' centroid, or a spell request no unit was seen at, is played at the
/// tapped tile's centre. A deploy seen where it stands, and a corpus deploy (no pos_source; its `tap` an object), is
/// played at `pos`. Plant: replay_plays_the_centroid.
#[test]
fn a_scenario_deploy_seen_as_a_centroid_or_never_seen_is_played_at_its_tapped_tile() {
    let deploy = |extra: &str| -> Deploy {
        serde_json::from_str(&format!(
            r#"{{"tick": 218, "side": 0, "card": "Rascals", "card_id": 26000053, "kind": "troop", "level": 11, "count": 3,
                "pos": [9500, 11262], "source": "tap_tile"{extra}}}"#
        ))
        .expect("a deploy parses")
    };
    let centroid = deploy(r#", "tap": [9500, 11500], "pos_source": "observed_spawn_centroid""#);
    assert_eq!(play_point(&centroid), [9500, 11500], "a centroid is played at the tapped tile");
    let request = deploy(r#", "tap": [14188, 13556], "pos_source": "tap_request_no_unit_observed""#);
    assert_eq!(play_point(&request), [14500, 13500], "a raw request is played at its tile centre");
    let seen = deploy(r#", "tap": [9500, 11500], "pos_source": "observed_spawn""#);
    assert_eq!(play_point(&seen), [9500, 11262], "a deploy seen where it stands is played there");
    let corpus = deploy(r#", "tap": {"x": 9500, "y": 11500}"#);
    assert_eq!(play_point(&corpus), [9500, 11262], "a corpus deploy is played at pos");
}

/// A deploy of a card that travels underground (a corpus Miner: `pos` is its tunnel's first frame, next to its own
/// King) is played at its `destination`, where it came up; the engine walks it there from the King itself. The same
/// deploy without a destination is played at `pos`, as every corpus deploy is. Plant: replay_plays_the_tunnel_start.
#[test]
fn a_tunnelling_deploy_is_played_at_its_destination() {
    let deploy = |extra: &str| -> Deploy {
        serde_json::from_str(&format!(
            r#"{{"tick": 1203, "side": 0, "card": "Miner", "card_id": 26000032, "kind": "troop", "level": 11, "count": 1,
                "pos": [9235, 1777], "source": "centroid", "tap": {{"x": 3500, "y": 1500}}{extra}}}"#
        ))
        .expect("a deploy parses")
    };
    assert_eq!(play_point(&deploy(r#", "destination": [3500, 1500]"#)), [3500, 1500], "a tunnel is played where it came up");
    assert_eq!(play_point(&deploy("")), [9235, 1777], "a corpus deploy with no destination is played at pos");
}

/// A SCENARIO BUILDING ROW IS LAID FROM ITS RAW TAP, resolved as a play's (`scenario_building_tap`, `issue_row`,
/// `BattleState::spawn_unit_tapped`): client 15.535.29's Cannon tapped at (9000, 14500), its box over the river, stood on
/// (8500, 13500), where the row's snapped `pos` (9500, 14500) through `spawn_unit` stands it as put. A corpus building
/// row, a scenario troop row and a tunnel row with a `destination` are not scenario building taps. Plant:
/// replay_stacks_scenario_buildings.
#[test]
fn a_scenario_building_row_is_laid_from_its_raw_tap() {
    use royalesim::state::BattleState;
    use royalesim::Team;
    let row = |card: &str, kind: &str, extra: &str| -> Deploy {
        serde_json::from_str(&format!(
            r#"{{"tick": 961, "side": 0, "card": "{card}", "card_id": 27000000, "kind": "{kind}", "level": 11, "count": 1,
                "pos": [9500, 14500], "source": "tap_tile"{extra}}}"#
        ))
        .expect("a deploy parses")
    };
    let db = common::cards();
    let scenario = row("Cannon", "building", r#", "tap": [9000, 14500], "pos_source": "snapped_tap""#);
    assert_eq!(scenario_building_tap(&scenario, &db), Some([9000, 14500]), "the raw tap, not the snapped pos");
    assert_eq!(scenario_building_tap(&row("Cannon", "building", r#", "tap": {"tick": 940, "native": [9000, 14500]}"#), &db), None, "a corpus building row");
    assert_eq!(scenario_building_tap(&row("Knight", "troop", r#", "tap": [9000, 14500]"#), &db), None, "a scenario troop row");
    assert_eq!(scenario_building_tap(&row("Cannon", "building", r#", "tap": [9000, 14500], "destination": [9500, 14500]"#), &db), None, "a tunnel row");
    let k = royalesim::fixed::SUBTILE_PER_MILLITILE;
    let laid = |issue: &dyn Fn(&mut BattleState) -> Result<(), royalesim::state::DeployError>| -> Vec<Vec2> {
        let mut s = BattleState::new(1, common::config());
        issue(&mut s).expect("the Cannon is laid");
        s.pending_spawns().iter().map(|&(_, _, p)| p).collect()
    };
    let pos = from_native(play_point(&scenario)[0], play_point(&scenario)[1]);
    let issued = laid(&|s| issue_row(s, &db, &scenario, Team::Blue, "Cannon", pos));
    let tapped = laid(&|s| s.spawn_unit_tapped(Team::Blue, "Cannon", Vec2::new(9000 * k, 14500 * k), None));
    assert_eq!(issued, tapped, "the row is not laid as spawn_unit_tapped lays its raw tap");
    // Not vacuous: through spawn_unit at its play point the row stands where it was put.
    let put = laid(&|s| s.spawn_unit(Team::Blue, "Cannon", pos, None));
    assert_eq!(put, vec![Vec2::new(9500 * k, 14500 * k)]);
    assert_ne!(issued, put, "vacuous: the row is laid where spawn_unit puts it");
}

/// A MIRROR play, as tools/make_replay_fixture.py `mirror_plays` publishes it (card Mirror, kind "mirror", the copy
/// under `mirrored`), is played as the copied card at the row's level; every other row as its own card; a mirror row
/// that names no copy as the Mirror itself, which the engine then refuses by name.
#[test]
fn a_mirror_row_plays_the_card_it_copied() {
    let deploy = |extra: &str| -> Deploy {
        serde_json::from_str(&format!(
            r#"{{"tick": 805, "side": 1, "card_id": 26000000, "level": 12, "count": 1, "pos": [9500, 20500], "source": "tap_tile"{extra}}}"#
        ))
        .expect("a deploy parses")
    };
    let copy = deploy(
        r#", "card": "Mirror", "kind": "mirror", "mirrored": {"card": "ElixirGolem", "card_id": 26000067},
            "mirror_evidence": "ElixirGolem at level 12, one above the side's ElixirGolem level 11""#,
    );
    assert_eq!(mirror_play(&copy), "ElixirGolem");
    assert_eq!(copy.level, Some(12), "the copy's own level is kept");
    let plain = deploy(r#", "card": "Knight", "kind": "troop""#);
    assert_eq!(mirror_play(&plain), "Knight");
    let unnamed = deploy(r#", "card": "Mirror", "kind": "mirror""#);
    assert_eq!(mirror_play(&unnamed), "Mirror");
    let mut s = royalesim::state::BattleState::new(0, common::config());
    assert!(
        matches!(s.spawn_unit(royalesim::Team::Red, &mirror_play(&unnamed), Vec2::new(9500 * royalesim::fixed::SUBTILE_PER_MILLITILE, 20500 * royalesim::fixed::SUBTILE_PER_MILLITILE), Some(12)), Err(royalesim::state::DeployError::UnsupportedCard(..))),
        "a mirror row with no copy is refused, never guessed"
    );
}

/// A CLONE'S COPY IS ROOTED AS "Clone": the recording names every copy by the Clone card's id (28000013), whatever
/// unit it copies, so the maker labels it "Clone", and a copy rooted as the unit it copies has no counterpart and is
/// never scored. The sample gains a Knight on 700 and a Clone cast on it 30 ticks later; the recording has neither, so
/// both are unmatched on the sim side, where the copy is listed under "Clone" and the Knight under its own name. Plant:
/// replay_roots_a_copy_as_its_unit (a copy roots as its unit: no "Clone" row).
#[test]
fn a_clones_copy_is_rooted_as_clone() {
    let row = |tick: u32, card: &str, card_id: i64, kind: &str| -> Deploy {
        serde_json::from_str(&format!(
            r#"{{"tick": {tick}, "side": 0, "card": "{card}", "card_id": {card_id}, "kind": "{kind}", "level": 11, "count": 1,
                "pos": [8500, 5500], "source": "tap_tile"}}"#
        ))
        .expect("a deploy parses")
    };
    let mut f = sample();
    f.deploys.push(row(700, "Knight", 26000000, "troop"));
    f.deploys.push(row(730, "Clone", 28000013, "spell"));
    f.deploys.sort_by_key(|d| d.tick);
    let r = play(&f);
    let roots: Vec<&str> = r.unmatched_sim.iter().map(|(_, _, root)| root.as_str()).collect();
    assert!(roots.contains(&"Knight"), "vacuous: the Knight never stood on the board: {roots:?}");
    assert!(roots.contains(&"Clone"), "no copy is rooted as Clone: {roots:?}");
}

/// A SCENARIO TROOP ROW IS PLAYED AT ITS RAW TAP under placement.TAP_SNAP = client16402_tile_centre
/// (`scenario_troop_tap`): the engine snaps it to the tile the maker's `pos` names, and the relocation off an own crown
/// tower reads the raw tap (placement.TOWER_TAP_PUSH). Oracle's line tap (4500, 7000) on side 0's princess box, whose
/// maker `pos` is the floor-snapped (4500, 7500), lands on (5500, 6500) as the client's Knight does
/// (tests/tower_tap_push.rs's line taps); played at `pos`, the push reads (4500, 7500), a tie, and goes the other way.
/// Under placement.TAP_SNAP = none the row plays its `pos` as before. Plant: replay_plays_the_snapped_tap.
#[test]
fn a_scenario_troop_row_is_played_at_its_raw_tap_under_the_snap() {
    let db = common::cards();
    let row: Deploy = serde_json::from_str(
        r#"{"tick": 200, "side": 0, "card": "Knight", "card_id": 26000000, "kind": "troop", "level": 11, "count": 1,
            "pos": [4500, 7500], "tap": [4500, 7000], "pos_source": "snapped_tap", "source": "tap_tile"}"#,
    )
    .expect("a deploy parses");
    let native = |x: i32, y: i32| Vec2::new(x * royalesim::fixed::SUBTILE_PER_MILLITILE, y * royalesim::fixed::SUBTILE_PER_MILLITILE);
    let s = royalesim::state::BattleState::new(0, common::config());
    assert_eq!(scenario_troop_tap(&s, &db, &row), Some([4500, 7000]), "the shipped snap plays the raw tap");
    assert_eq!(resolve_on_board(&s, &db, &row), Some(native(5500, 6500)), "the line tap does not land on the client's tile");
    // Not vacuous: the maker's pos, played as the tap, lands elsewhere.
    let knight = db.index("Knight").expect("Knight loads");
    assert_ne!(s.resolve_point(royalesim::Team::Blue, knight, native(4500, 7500)), native(5500, 6500), "vacuous: pos and tap land alike");
    // Under TAP_SNAP none the row plays its pos, as before.
    let mut cfg = common::config();
    cfg.calib.placement_tap_snap = royalesim::state::TapSnap::None;
    let none = royalesim::state::BattleState::new(0, cfg);
    assert_eq!(scenario_troop_tap(&none, &db, &row), None);
}

/// A corpus troop row is resolved on the board of its TAP tick when that tick is before its issue tick: its
/// placements-log tap is an object with a `tick` (20260918-134739's Goblins, tapped on 204 on the tile of a Rage
/// cast on 202, are laid one tile over in the client though they appear on 228). A tap on the issue tick itself, a
/// scenario row (its tap an [x, y] pair), a row with no tap, a spell and a building are resolved when issued.
/// Plant: replay_resolves_at_issue.
#[test]
fn a_corpus_troop_is_resolved_on_the_board_of_its_tap_tick() {
    let row = |kind: &str, extra: &str| -> Deploy {
        serde_json::from_str(&format!(
            r#"{{"tick": 228, "side": 0, "card": "Goblins", "card_id": 26000002, "kind": "{kind}", "level": 11, "count": 4,
                "pos": [3500, 1500], "source": "tap_tile"{extra}}}"#
        ))
        .expect("a deploy parses")
    };
    let tapped = r#", "tap": {"tick": 204, "native": [3500, 1500], "cycled": true}"#;
    assert_eq!(resolve_tick(&row("troop", tapped)), Some(204), "tapped on 204, issued on 227: resolved on 204");
    assert_eq!(resolve_tick(&row("troop", r#", "tap": {"tick": 227, "native": [3500, 1500]}"#)), None, "a tap on the issue tick");
    assert_eq!(resolve_tick(&row("troop", r#", "tap": [3500, 1500]"#)), None, "a scenario row");
    assert_eq!(resolve_tick(&row("troop", "")), None, "a row with no tap");
    assert_eq!(resolve_tick(&row("spell", tapped)), None, "a spell");
    assert_eq!(resolve_tick(&row("building", tapped)), None, "a building");
}

/// Every row of the committed sample is a troop that carries its placements-log tap, 22 to 36 ticks before its units
/// appear, and the report says it was resolved on that tap's tick. The play is the one the gates above pin: under the
/// shipped ledger the resolution does not read the board, so the tick changes nothing here. Plant:
/// replay_resolves_at_issue.
#[test]
fn the_sample_rows_are_resolved_on_their_tap_ticks() {
    let f = sample();
    let r = play(&f);
    for d in &f.deploys {
        let tap = d.tap.as_ref().and_then(|t| t.get("tick")).and_then(|t| t.as_u64()).unwrap_or_else(|| panic!("{d:?} carries no tap tick")) as u32;
        let issued = r.deploys.iter().find(|i| i.tick == d.tick && i.side == d.side && Some(&i.card) == d.card.as_ref()).unwrap_or_else(|| panic!("deploy {d:?} not issued"));
        assert_eq!(issued.resolved_on, Some(tap), "{} at {}: resolved on {:?}, tapped on {tap}", issued.card, d.tick, issued.resolved_on);
        assert_eq!(issued.issued_at + 1, d.tick, "{} at {}: still issued on the tick before", issued.card, d.tick);
    }
    assert_eq!(r.deploys.iter().filter(|i| i.resolved_on.is_some()).count(), 6, "{:?}", r.deploys);
}

/// Why the tick matters: the engine's placement resolution reads the board. Under placement.TROOP_TOWER_TAPS the
/// sample's Skeletons tap on the own king tile goes to the tile behind the king on an empty board, and elsewhere once
/// a building stands on that tile, so one row resolved on its tap tick's board and on its issue tick's can land
/// apart.
#[test]
fn the_same_row_resolves_elsewhere_once_a_building_stands_on_its_landing_tile() {
    use royalesim::state::{BattleState, TapSnap, TroopTowerTaps};
    let k = royalesim::fixed::SUBTILE_PER_MILLITILE;
    let mut cfg = common::config();
    cfg.calib.placement_troop_tower_taps = TroopTowerTaps::HalfOpenRelocate;
    cfg.calib.placement_tap_snap = TapSnap::TileCentre;
    let db = common::cards();
    let mut s = BattleState::new(1, cfg);
    let row: Deploy = serde_json::from_str(
        r#"{"tick": 603, "side": 0, "card": "Skeletons", "card_id": 26000010, "kind": "troop", "level": 11, "count": 3,
            "pos": [8500, 1500], "source": "tap_tile", "tap": {"tick": 577, "native": [8500, 1500], "cycled": true}}"#,
    )
    .expect("a deploy parses");
    let empty = resolve_on_board(&s, &db, &row).expect("Skeletons load");
    assert_eq!(empty, Vec2::new(8500 * k, 500 * k), "on an empty board the king tap goes to the tile behind the king");
    s.spawn_unit(royalesim::Team::Blue, "Cannon", Vec2::new(8500 * k, 500 * k), None).expect("a Cannon is placed as given");
    s.tick();
    let built = resolve_on_board(&s, &db, &row).expect("Skeletons load");
    assert_ne!(built, empty, "a building on the landing tile must move the landing");
}

/// A SPAWNER'S EMISSION IS ROOTED THROUGH ITS SPAWNER, whatever record its unit is. The Furnace (FirespiritHut) puts
/// down the card FireSpirits' own unit on an interval, and the recording labels each spirit with the Furnace's card
/// id (client 16.402, 20260920-071744 and 071056: its spirits every 100 ticks from its deploy + 38). The harness rooted
/// the engine's spirits as a FireSpirits deploy, so the recording's had no counterpart. A synthetic fixture: one
/// Furnace, its first spirit in the truth on the tick the engine emits it; the spirit must pair, through the spawner,
/// and nothing of the engine's is left over. Plant: replay_roots_an_emitted_card_as_deployed.
#[test]
fn a_spawners_emission_whose_unit_is_a_card_is_rooted_through_its_spawner() {
    let n = 91usize;
    let ticks: Vec<u32> = (0..n as u32).collect();
    let col = |v: i64, frames: usize| format!("[{v}, {frames}]");
    let entity = |key: i64, role: &str, unit: &str, max_hp: i64, t0: usize, x: i64, y: i64| -> String {
        let frames = n - t0;
        format!(
            r#"{{"key": {key}, "side": 0, "card_id": 27000010, "card": "FirespiritHut", "role": "{role}", "unit": "{unit}",
                "level": 11, "max_hp": {max_hp}, "t0": {t0}, "n": {frames}, "x": {}, "y": {}, "hp": {}, "target": {},
                "path_n": {}, "state": {}}}"#,
            col(x, frames),
            col(y, frames),
            col(max_hp, frames),
            col(-1, frames),
            col(0, frames),
            col(4, frames)
        )
    };
    let furnace = entity(7, "summon", "Furnace_rework", 727, 10, 8500, 500);
    let spirit = entity(9, "spawned", "FireSpirits", 215, 48, 8500, 1500);
    let text = format!(
        r#"{{"format": "{FORMAT}", "deploy_tick_convention": "{DEPLOY_TICK_CONVENTION}", "capture": "synthetic-furnace",
            "frame": {{"blue_native_side": 0, "transform": "identity"}}, "truth_stride": 1, "playable": true,
            "ticks": {{"first": 0, "last": {last}, "frames": {n}}}, "tower_level": {{"0": 11, "1": 11}},
            "decks": {{"0": {{"deploy_order": ["FirespiritHut"]}}, "1": {{"deploy_order": ["Knight"]}}}},
            "deploys": [{{"tick": 10, "side": 0, "card": "FirespiritHut", "card_id": 27000010, "kind": "building",
                "level": 11, "count": 1, "keys": [7], "pos": [8500, 500], "source": "centroid"}}],
            "truth": {{"ticks": {ticks:?}, "entities": [{furnace}, {spirit}]}}}}"#,
        last = n - 1
    );
    let f = Fixture::from_str(&text).expect("the synthetic fixture parses");
    let r = replay(&f, &common::cards(), &register(), &Options::default()).expect("the synthetic fixture replays");
    let hut = r.pairs.iter().find(|p| p.truth_key == 7).unwrap_or_else(|| panic!("the Furnace did not pair: {:?}", r.pairs));
    assert_eq!(hut.root_how, "deployed");
    let p = r.pairs.iter().find(|p| p.truth_key == 9).unwrap_or_else(|| {
        panic!("the Furnace's spirit did not pair: pairs {:?}, the engine's unmatched {:?}", r.pairs, r.unmatched_sim)
    });
    assert_eq!((p.root.as_str(), p.sim_card.as_str(), p.root_how.as_str()), ("FirespiritHut", "FireSpirits", "spawner"), "{p:?}");
    assert!(p.sim_first_tick.abs_diff(p.truth_first_tick) <= 2, "the spirit pairs with the engine's first emission: {p:?}");
    assert!(r.unmatched_sim.iter().all(|(_, _, root)| root != "FireSpirits"), "an engine spirit rooted as a deploy: {:?}", r.unmatched_sim);
}

/// A FORM ROW (tools/make_replay_fixture.py `deploy_form`) spawns its form's own card: an evolved play (form "ev1") the
/// evolution, a hero play (form "hero") the hero form. The truth names both by their base card, and so does the harness
/// (`base_of_form`): the evolved Cannon pairs as "Cannon", the hero as "Musketeer". The deck entry is marked with the form
/// its rows play (`deck_form`), which gives the hero her button, and a row of kind "ability" presses it: the turret it
/// puts down roots to "Musketeer" too. A row whose form does not load plays its base card. A VARIANT row (a "base"
/// row of a variant card whose form_row is one of its forms: the Merge Maiden) plays its form_row; a variant row naming
/// no form of it, a Mirror row whose form_row names a card, and a plain card's row do not (plant:
/// replay_refuses_a_variant_row).
#[test]
fn a_form_row_spawns_its_form_and_its_units_score_as_the_base_card() {
    let db = common::cards();
    let row = |card: &str, form: &str, form_row: &str| -> Deploy {
        serde_json::from_str(&format!(
            r#"{{"tick": 20, "side": 0, "card": "{card}", "card_id": 0, "kind": "troop", "level": 11, "count": 1,
                "pos": [3500, 5500], "source": "tap_tile", "form": "{form}", "form_row": "{form_row}"}}"#
        ))
        .expect("a deploy parses")
    };
    assert_eq!(deploy_play(&row("Cannon", "ev1", "Cannon_EV1"), &db), "Cannon_EV1");
    assert_eq!(deploy_play(&row("Musketeer", "hero", "Musketeer_hero"), &db), "Musketeer_hero");
    assert_eq!(deploy_play(&row("Musketeer", "base", "Musketeer"), &db), "Musketeer");
    // A form the engine does not load plays its base card: the first of these evolved rows the table has no card for
    // (the Giant's is NotInUse in the table; the Lumberjack's, RageBarbarian_EV1, is not simulated yet).
    let unloaded = ["Giant", "RageBarbarian"]
        .into_iter()
        .find(|c| db.index(&format!("{c}_EV1")).is_none())
        .expect("vacuous: every listed form loads; name one that does not");
    assert_eq!(deploy_play(&row(unloaded, "ev1", &format!("{unloaded}_EV1")), &db), unloaded, "a form the engine does not load plays its base card");
    let mm = db.index("MergeMaiden").expect("the Merge Maiden loads");
    assert!(db.get(mm).variant().is_some(), "vacuous: the Merge Maiden is not a variant card");
    for form in ["MergeMaiden_Mounted", "MergeMaiden_Normal"] {
        assert_eq!(deploy_play(&row("MergeMaiden", "base", form), &db), form, "a variant row plays its form");
    }
    assert_eq!(deploy_play(&row("MergeMaiden", "base", "Knight"), &db), "MergeMaiden", "a form_row that is no form of the card");
    assert_eq!(deploy_play(&row("Mirror", "base", "Cannon"), &db), "Mirror", "a Mirror's copy is never read off form_row");
    assert_eq!(deploy_play(&row("Knight", "base", "Musketeer"), &db), "Knight", "a loadable card's row plays its own card");
    for (form, base) in [("Cannon_EV1", "Cannon"), ("Skeletons_EV1", "Skeletons"), ("Musketeer_hero", "Musketeer"), ("Knight", "Knight")] {
        assert_eq!(base_of_form(&db, form), base);
    }

    let n = 160usize;
    let ticks: Vec<u32> = (0..n as u32).collect();
    let col = |v: i64, frames: usize| format!("[{v}, {frames}]");
    let entity = |key: i64, card_id: i64, card: &str, max_hp: i64, t0: usize, x: i64, y: i64| -> String {
        let frames = n - t0;
        format!(
            r#"{{"key": {key}, "side": 0, "card_id": {card_id}, "card": "{card}", "role": "troop", "unit": null,
                "level": 11, "max_hp": {max_hp}, "t0": {t0}, "n": {frames}, "x": {}, "y": {}, "hp": {}, "target": {},
                "path_n": {}, "state": {}}}"#,
            col(x, frames),
            col(y, frames),
            col(max_hp, frames),
            col(-1, frames),
            col(0, frames),
            col(4, frames)
        )
    };
    let hero = entity(7, 203000014, "Musketeer", 721, 20, 3500, 5500);
    let cannon = entity(8, 13000096, "Cannon", 824, 30, 14500, 5500);
    let text = format!(
        r#"{{"format": "{FORMAT}", "deploy_tick_convention": "{DEPLOY_TICK_CONVENTION}", "capture": "synthetic-forms",
            "frame": {{"blue_native_side": 0, "transform": "identity"}}, "truth_stride": 1, "playable": true,
            "ticks": {{"first": 0, "last": {last}, "frames": {n}}}, "tower_level": {{"0": 11, "1": 11}},
            "decks": {{"0": {{"deploy_order": ["Musketeer", "Cannon"]}}, "1": {{"deploy_order": ["Knight"]}}}},
            "deploys": [
              {{"tick": 20, "side": 0, "card": "Musketeer", "card_id": 26000014, "kind": "troop", "level": 11, "count": 1,
                "keys": [7], "pos": [3500, 5500], "source": "tap_tile", "form": "hero", "form_row": "Musketeer_hero"}},
              {{"tick": 30, "side": 0, "card": "Cannon", "card_id": 27000000, "kind": "building", "level": 11, "count": 1,
                "keys": [8], "pos": [14500, 5500], "source": "tap_tile", "form": "ev1", "form_row": "Cannon_EV1"}},
              {{"tick": 121, "side": 0, "card": "Musketeer", "card_id": 26000014, "kind": "ability", "level": 11, "count": 0,
                "pos": [0, 0], "source": "ability_press", "form": "hero", "form_row": "Musketeer_hero"}}],
            "truth": {{"ticks": {ticks:?}, "entities": [{hero}, {cannon}]}}}}"#,
        last = n - 1
    );
    let f = Fixture::from_str(&text).expect("the synthetic fixture parses");
    assert_eq!(deck_form(&f, 0, "Musketeer", &db), royalesim::card::FORM_HERO);
    assert_eq!(deck_form(&f, 0, "Cannon", &db), 1, "an evolution is form 1");
    assert_eq!(deck_form(&f, 1, "Knight", &db), 0);
    let r = replay(&f, &db, &register(), &Options::default()).expect("the synthetic fixture replays");
    for (key, root, sim_card) in [(7, "Musketeer", "Musketeer_hero"), (8, "Cannon", "Cannon_EV1")] {
        let p = r.pairs.iter().find(|p| p.truth_key == key).unwrap_or_else(|| panic!("key {key} did not pair: {:?} {:?}", r.pairs, r.unmatched_sim));
        assert_eq!((p.root.as_str(), p.sim_card.as_str(), p.root_how.as_str()), (root, sim_card, "deployed"), "{p:?}");
    }
    let press = r.deploys.iter().find(|d| d.card == "Musketeer ability").expect("the press is issued");
    assert!(press.result.is_ok(), "the press is taken: {press:?}");
    assert!(r.unmatched_sim.iter().any(|(_, _, root)| root == "Musketeer"), "the turret roots to its hero: {:?}", r.unmatched_sim);
}


/// THE BATTLE'S END (`towers_down_agree`): the score stops at the engine's end only when the client's battle is over on
/// the same tick, which its crown towers decide. On the sample's first frame every tower stands in both, so they agree;
/// a truth tower shown at 0 hp on that frame (as a capture shows a fallen King Tower after its battle) is down in the
/// client and up in the engine, so they do not.
#[test]
fn the_score_stops_at_the_end_only_when_both_battles_are_over() {
    let f = sample();
    let mut truth = TruthTable::decode(f.truth.as_ref().expect("the sample has truth")).expect("the truth decodes");
    let (cfg, _) = config_for(&f, common::cards()).expect("the sample configures");
    let s = royalesim::state::BattleState::new(0, cfg);
    let first = truth.ticks[0];
    assert!(towers_down_agree(&f, &truth, &s, first), "every crown tower stands in both on the first frame");
    let t = &f.towers[0];
    let key = f.truth.as_ref().unwrap().entities.iter().find(|e| e.card_id == -1 && e.side == t.side).map(|e| e.key);
    let k = truth.entities.iter().position(|e| e.card_id == -1 && e.side == t.side && Some(e.key) == key).expect("a tower");
    let (t0, rows) = &mut truth.rows[k];
    let i = 0usize.saturating_sub(*t0);
    let mut row = rows[i].expect("the tower has a first row");
    row.hp = 0;
    rows[i] = Some(row);
    let _ = t;
    assert!(!towers_down_agree(&f, &truth, &s, first), "a tower down in the client and up in the engine: the ends differ");
    let r = play(&f);
    assert_eq!(r.engine_end_tick, None, "the sample's battle does not end");
    assert_eq!(r.score_until, None, "nothing is cut when the engine's battle does not end");
}


/// MEMBERS ON ONE POINT (a Ram and its Rider, created together on one spot) are told apart by their first hp: the tie
/// cost decides only between assignments of equal total distance. 20260920-003751's Ram (1766) and Rider (593) were paired
/// crosswise by order, and neither's hp matched on any tick.
#[test]
fn members_on_one_point_pair_by_their_first_hp() {
    let at = |x: i32, y: i32| Vec2::new(x * royalesim::fixed::SUBTILE_PER_MILLITILE, y * royalesim::fixed::SUBTILE_PER_MILLITILE);
    let p = at(14500, 8500);
    let truth = vec![(1443u32, vec![Some(p), Some(p)])];
    let sim = vec![(1442u32, vec![p, p])];
    let pairs = |got: Vec<(usize, usize, usize, usize)>| -> Vec<(usize, usize)> {
        let mut m: Vec<(usize, usize)> = got.iter().map(|&(_, mi, _, si)| (mi, si)).collect();
        m.sort();
        m
    };
    let got = pairs(pair_groups_hp(&truth, &sim, &[vec![Some(593), Some(1766)]], &[vec![1766, 593]], PAIR_WINDOW_TICKS));
    assert_eq!(got, vec![(0, 1), (1, 0)], "the 593 with the 593 and the 1766 with the 1766");
    assert_eq!(pairs(pair_groups(&truth, &sim, PAIR_WINDOW_TICKS)), vec![(0, 0), (1, 1)], "without hp, by order");
    // distance still decides first: the member 1000 away goes to the far truth point whatever its hp
    let truth2 = vec![(1443u32, vec![Some(p), Some(at(15500, 8500))])];
    let got = pairs(pair_groups_hp(&truth2, &sim_far(p, at(15500, 8500)), &[vec![Some(593), Some(1766)]], &[vec![593, 1766]], PAIR_WINDOW_TICKS));
    assert_eq!(got, vec![(0, 1), (1, 0)], "positions decide before hp");
}

fn sim_far(near: Vec2, far: Vec2) -> Vec<(u32, Vec<Vec2>)> {
    vec![(1442u32, vec![far, near])]
}


/// A capture runs the card values of the client that recorded it (`own_client_card_values`): a fixture naming client
/// 15.535.29 runs cards.CLIENT16402_VALUES = none and its report says so; one naming no client (the corpus maker's, the
/// sample) or 16.402 runs the ledger's arm; a run that overrides the key runs its override. Plant:
/// replay_card_values_by_ledger.
#[test]
fn a_capture_runs_the_card_values_of_the_client_that_recorded_it() {
    use royalesim::state::{Calib, CardValuesArm};
    let shipped = Calib::shipped().card_values;
    assert_eq!(shipped, CardValuesArm::Client16402, "the ledger ships the 16.402 values; this test reads a capture that differs");
    let none = std::collections::BTreeMap::new();
    let plain = sample();
    assert!(plain.card_table.is_none(), "the sample is a corpus capture and names no client");
    assert_eq!(config_for_with(&plain, common::cards(), None, &none).unwrap().0.calib.card_values, shipped);
    let mut old = sample();
    old.card_table = Some(CardTable { game_version: Some("15.535.29".to_string()) });
    assert_eq!(
        config_for_with(&old, common::cards(), None, &none).unwrap().0.calib.card_values,
        CardValuesArm::None,
        "a 15.535.29 capture ran the tables' values"
    );
    let r = replay(&old, &common::cards(), &register(), &Options::default()).expect("the sample replays as a 15.535.29 capture");
    assert_eq!(r.card_values_client.as_deref(), Some("15.535.29"), "the report does not name the client whose values it ran");
    assert!(r.notes.iter().any(|n| n.contains("arm none")), "the notes do not say the key ran at arm none: {:?}", r.notes);
    assert!(!r.level_deviations.iter().any(|n| n.contains("card values")), "the client is filed as a level deviation");
    assert_eq!(play(&plain).card_values_client, None, "a corpus capture names no client");
    let mut new = sample();
    new.card_table = Some(CardTable { game_version: Some("16.402.7".to_string()) });
    assert_eq!(config_for_with(&new, common::cards(), None, &none).unwrap().0.calib.card_values, shipped, "a 16.402 capture ran the 16.402 values");
    let ledger: serde_json::Value = serde_json::from_str(include_str!("../../../data/calibration.json")).unwrap();
    let value = ledger.pointer("/cards/CLIENT16402_VALUES/value").expect("the ledger carries the key's value");
    let mut ov = std::collections::BTreeMap::new();
    ov.insert(CARD_VALUES_KEY.to_string(), value.to_string());
    assert_eq!(
        config_for_with(&old, common::cards(), None, &ov).unwrap().0.calib.card_values,
        shipped,
        "a run that overrides the key runs its override, whatever the fixture's client"
    );
}

/// A TRUTH ENTITY WITH NO HITPOINTS AT ALL (max_hp below 0: the Hero Tombstone's visual dummy, NO_DAMAGE, UNTARGETABLE,
/// NO_CHECKCOLLISIONS) is paired with nothing, as an unknown object is. A copy of a troop's row made such a dummy and
/// put a frame ahead of it, first in its group, takes no pair and leaves every pair as the sample's own.
#[test]
fn a_truth_entity_with_no_hitpoints_takes_no_pair() {
    let pairs = |r: &Report| -> Vec<(i64, u32, u32)> {
        r.pairs.iter().map(|p| (p.truth_key, p.sim_index, p.sim_generation)).collect()
    };
    let base = play(&sample());
    let mut f = sample();
    let truth = f.truth.as_mut().expect("the sample carries its truth");
    let k = truth
        .entities
        .iter()
        .position(|e| e.role != "tower" && e.max_hp > 0 && e.t0 > 0)
        .expect("a unit row after the first frame");
    let mut dummy = truth.entities[k].clone();
    dummy.key = truth.entities.iter().map(|e| e.key).max().unwrap_or(0) + 1;
    dummy.max_hp = -1;
    dummy.t0 -= 1;
    let key = dummy.key;
    truth.entities.push(dummy);
    let r = play(&f);
    assert!(!r.pairs.iter().any(|p| p.truth_key == key), "the dummy took a pair");
    assert_eq!(pairs(&r), pairs(&base), "the dummy moved a pair");
}

/// A TRUTH ENTITY WITH NO HITPOINTS THAT NOTHING TARGETS IS NOT SCORED (`unscored_dummies`; Sim's ruling 2026-10-02):
/// the Hero Tombstone's dummy scored its whole life as missing. Such a copy of a troop's row adds nothing to the score and
/// is not unmatched, and the report lists it; made a target of another entity on one frame, it is scored as missing
/// again. Plant: replay_scores_a_dummy.
/// The sample with a no-hitpoint copy of a troop's row added (its key, its card); when `targeted`, another unit's
/// target column names it on that unit's first frame.
fn with_dummy(targeted: bool) -> (Fixture, i64, String) {
    let mut f = sample();
    let truth = f.truth.as_mut().expect("the sample carries its truth");
    let k = truth
        .entities
        .iter()
        .position(|e| e.role != "tower" && e.max_hp > 0 && e.t0 > 0)
        .expect("a unit row after the first frame");
    let mut dummy = truth.entities[k].clone();
    dummy.key = truth.entities.iter().map(|e| e.key).max().unwrap_or(0) + 1;
    dummy.max_hp = -1;
    let (key, card) = (dummy.key, dummy.card.clone().unwrap_or_default());
    truth.entities.push(dummy);
    if targeted {
        let other = truth.entities.iter().position(|e| e.role != "tower" && e.key != key && e.n > 1).expect("another unit row");
        let n = truth.entities[other].n as u64;
        truth.entities[other].target = vec![serde_json::json!(key), serde_json::json!(1), serde_json::Value::Null, serde_json::json!(n - 1)];
    }
    (f, key, card)
}

/// ONE TICK, SCORED ONCE: the sample with its last frame repeated 50 times, as the client's recording repeats its last
/// tick after the match ends (sp-hogs-musk-s0: tick 931 on 5,170 frames). Scored as the sample is, the 50 copies
/// counted. Plant: replay_scores_repeated_frames.
#[test]
fn a_repeated_tick_is_scored_once() {
    let base = play(&sample());
    let mut f = sample();
    let truth = f.truth.as_mut().expect("the sample carries its truth");
    let frames = truth.ticks.len();
    let last = *truth.ticks.last().expect("a frame");
    truth.ticks.extend(std::iter::repeat(last).take(50));
    let mut alive = 0;
    for e in truth.entities.iter_mut().filter(|e| e.t0 + e.n == frames) {
        e.n += 50;
        for col in [&mut e.x, &mut e.y, &mut e.hp, &mut e.target, &mut e.path_n, &mut e.state] {
            let run = col.last_mut().expect("an RLE column");
            *run = serde_json::json!(run.as_u64().expect("a run length") + 50);
        }
        alive += 1;
    }
    assert!(alive > 6, "vacuous: only {alive} entities stand on the last frame");
    let r = play(&f);
    assert_eq!((base.repeated_frames, r.repeated_frames), (0, 50), "the frames skipped");
    assert_eq!(r.score.unit_ticks, base.score.unit_ticks, "a repeated tick was scored again");
}

/// A HERO'S DISPLAY TWIN IS NOT SCORED (the maker's display_twins, role "display"; parity 2026-10-15): a copy of a unit's
/// row marked display takes no pair, is not listed unmatched, and adds nothing to the score; marked a summon (the vacuity
/// check), the same copy is scored as missing. Plant: replay_scores_display_twins.
#[test]
fn a_display_twin_is_not_scored() {
    let base = play(&sample());
    let twin = |role: &str| {
        let mut f = sample();
        let truth = f.truth.as_mut().expect("the sample carries its truth");
        let k = truth.entities.iter().position(|e| e.role != "tower" && e.max_hp > 0 && e.t0 > 0).expect("a unit row after the first frame");
        let mut t = truth.entities[k].clone();
        t.key = truth.entities.iter().map(|e| e.key).max().unwrap_or(0) + 1;
        t.role = role.to_string();
        let key = t.key;
        truth.entities.push(t);
        (play(&f), key)
    };
    let (r, key) = twin("display");
    assert!(!r.pairs.iter().any(|p| p.truth_key == key), "the display twin took a pair");
    assert!(!r.unmatched_truth.iter().any(|(t, _)| *t == key), "the display twin is listed as unmatched");
    assert_eq!((r.score.unit_ticks, r.score.missing_in_sim), (base.score.unit_ticks, base.score.missing_in_sim), "the display twin was scored");
    let (s, _) = twin("summon");
    assert!(s.score.missing_in_sim > base.score.missing_in_sim, "vacuous: the same copy as a summon was not scored as missing");
}

#[test]
fn a_dummy_nothing_targets_is_not_scored() {
    let base = play(&sample());
    let (f, key, card) = with_dummy(false);
    let r = play(&f);
    assert_eq!(r.unscored_dummies, vec![(key, card)], "the report's list");
    assert!(!r.unmatched_truth.iter().any(|(t, _)| *t == key), "the dummy is listed as unmatched");
    assert_eq!((r.score.unit_ticks, r.score.missing_in_sim), (base.score.unit_ticks, base.score.missing_in_sim), "the dummy was scored");
    // Targeted once (another entity's target column names it on its first frame), it is scored as missing.
    let (g, _, _) = with_dummy(true);
    let r = play(&g);
    assert!(r.unscored_dummies.is_empty(), "a targeted entity was skipped");
    assert!(r.score.missing_in_sim > base.score.missing_in_sim, "the targeted dummy was not scored as missing");
}

/// A BUFF'S DEATH SPAWN IS ROOTED AS THE RECORDING NAMES IT: the Mother Witch's hog and the Goblin Curse's goblin, whose
/// card the client reports as -1, are CARDLESS_ROOT (sweep-WitchMother, sweep-GoblinCurse); a deployed card's unit is
/// not. Plant: replay_roots_buff_spawn_by_unit.
#[test]
fn a_buff_death_spawn_is_rooted_cardless() {
    let db = common::cards();
    for unit in ["VoodooHog", "GoblinCurseGoblin"] {
        assert!(db.index(unit).is_some(), "the scene drifted: no {unit} in the tables");
        assert_eq!(buff_death_spawn_root(&db, unit), Some(CARDLESS_ROOT), "{unit}");
    }
    assert_eq!(buff_death_spawn_root(&db, "Knight"), None, "a deployed card's unit");
}

/// A SCHEDULED DEATH AREA'S UNIT IS LOOKED FOR OVER THE AREA'S SCHEDULE: the Suspicious Bush's goblins come 13 and 14 ticks
/// after its death (sweep-SuspiciousBush), past DEATH_SPAWN_LOOKBACK; a death spawn proper keeps it. Plant:
/// replay_scheduled_lookback_short.
#[test]
fn a_scheduled_death_areas_unit_is_looked_for_over_its_schedule() {
    let db = common::cards();
    let (parents, lookback) = death_spawn_parents(&db, "BushGoblin").expect("the Bush's goblin roots to a death");
    assert!(parents.iter().any(|p| p == "SuspiciousBush"), "its parents: {parents:?}");
    assert_eq!(lookback, SCHEDULED_DEATH_LOOKBACK, "the Bush's goblin");
    assert!(lookback >= 14, "the lookback misses the second goblin");
    let (_, golemite) = death_spawn_parents(&db, "Golemite").expect("the Golemite roots to a death");
    assert_eq!(golemite, DEATH_SPAWN_LOOKBACK, "a death spawn proper");
}

/// A UNIT THAT IS BOTH A DEATH SPAWN AND A SCHEDULED DEATH AREA'S IS LOOKED FOR AMONG BOTH (`Roots::death_parents`): the
/// Skeleton is the Tombstone's death spawn (DEATH_SPAWN_LOOKBACK) and the Hero Tombstone's monster's death area's four
/// (SCHEDULED_DEATH_LOOKBACK). Read from the death spawn map alone, the monster's Skeletons rooted to nothing
/// (sp-hero2-Tombstone-death-s0, t390). Plant: replay_scheduled_parents_shadowed.
#[test]
fn a_skeleton_is_looked_for_among_both_its_death_parents() {
    let db = common::cards();
    let parents = death_parent_lookbacks(&db, "Skeleton");
    assert!(parents.iter().any(|(p, l)| p == "Tombstone" && *l == DEATH_SPAWN_LOOKBACK), "the Tombstone's death spawn: {parents:?}");
    assert!(
        parents.iter().any(|(p, l)| p.starts_with("TombstoneHero_Monster") && *l == SCHEDULED_DEATH_LOOKBACK),
        "the Hero Tombstone's monster's death area: {parents:?}"
    );
}

/// THE BUSH'S GOBLINS ROOT TO THE BUSH ON THE BOARD (`register_new`): the deaths the rooting reads are kept as long as the
/// longest lookback, so the goblins its death area puts down 13 and 14 ticks after it died find it. Pruned at
/// DEATH_SPAWN_LOOKBACK they rooted to nothing (sweep-SuspiciousBush's two goblins, 210 unit-ticks, after the lookback
/// above had been widened). Plant: replay_recent_deaths_pruned_short.
#[test]
fn a_suspicious_bushs_goblins_are_rooted_to_the_bush() {
    let row: Deploy = serde_json::from_str(
        r#"{"tick": 1000, "side": 0, "card": "SuspiciousBush", "card_id": 26000097, "kind": "troop", "level": 11, "count": 1,
            "pos": [14500, 14500], "source": "tap_tile"}"#,
    )
    .expect("a deploy parses");
    let mut f = sample();
    f.decks.entry("0".to_string()).or_default().deploy_order.insert(0, "SuspiciousBush".to_string());
    f.deploys.push(row);
    f.deploys.sort_by_key(|d| d.tick);
    let r = play(&f);
    let play = r.deploys.iter().find(|d| d.tick == 1000 && d.card == "SuspiciousBush").expect("the play is issued");
    assert!(play.result.is_ok(), "the play is taken: {play:?}");
    let unrooted = r.unmatched_sim.iter().filter(|(_, _, root)| root == "BushGoblin").count();
    let rooted = r.unmatched_sim.iter().filter(|(_, _, root)| root == "SuspiciousBush").count();
    assert_eq!(unrooted, 0, "a goblin rooted as itself: {:?}", r.unmatched_sim);
    assert!(rooted >= 3, "vacuous: the bush and its two goblins did not all stand ({rooted} rooted to it)");
}

/// A SKELETON KING'S SOUL IS ROOTED TO ITS KING (`register_new`): the units his button puts down are copies (state.rs
/// `soul_pass`, 1 hitpoint), and the recording names them by the King's card, as it names any unit a button puts down;
/// a Clone spell's copy stays "Clone" (`a_clones_copy_is_rooted_as_clone`). Plant: replay_roots_a_soul_as_clone.
#[test]
fn a_skeleton_kings_soul_is_rooted_to_its_king() {
    let row = |tick: u32, kind: &str, count: u32, source: &str| -> Deploy {
        serde_json::from_str(&format!(
            r#"{{"tick": {tick}, "side": 0, "card": "SkeletonKing", "card_id": 26000069, "kind": "{kind}", "level": 11,
                "count": {count}, "pos": [8500, 5500], "source": "{source}", "form": "base", "form_row": "SkeletonKing"}}"#
        ))
        .expect("a deploy parses")
    };
    let mut f = sample();
    // A champion's button comes from the deck: the sample's side 0 has no Skeleton King, so he goes first in it.
    f.decks.entry("0".to_string()).or_default().deploy_order.insert(0, "SkeletonKing".to_string());
    f.deploys.push(row(700, "troop", 1, "tap_tile"));
    f.deploys.push(row(760, "ability", 0, "ability_press"));
    f.deploys.sort_by_key(|d| d.tick);
    let r = play(&f);
    let press = r.deploys.iter().find(|d| d.card == "SkeletonKing ability").expect("the press is issued");
    assert!(press.result.is_ok(), "the press is taken: {press:?}");
    let kings = r.unmatched_sim.iter().filter(|(_, _, root)| root == "SkeletonKing").count();
    let clones = r.unmatched_sim.iter().filter(|(_, _, root)| root == "Clone").count();
    assert_eq!(clones, 0, "a soul rooted as Clone: {:?}", r.unmatched_sim);
    assert!(kings >= 2, "vacuous: no soul stood on the board (rooted to the King: {kings}, the King included)");
}

/// THE EVO GOBLIN BARREL'S DECOY DUMMIES ARE ROOTED TO THE GOBLIN BARREL (the harness's spell casts): the engine casts the
/// decoy barrel with the form (card.rs `EvoDef::mirror`), and the recording names its GoblinDummies by the Goblin Barrel.
/// Plant: replay_decoy_unrooted.
#[test]
fn an_evo_goblin_barrels_decoy_dummies_are_rooted_to_the_goblin_barrel() {
    let row: Deploy = serde_json::from_str(
        r#"{"tick": 700, "side": 0, "card": "GoblinBarrel", "card_id": 28000004, "kind": "spell", "level": 11, "count": 1,
            "pos": [14500, 22500], "source": "tap_tile", "form": "ev1", "form_row": "GoblinBarrel_EV1"}"#,
    )
    .expect("a deploy parses");
    let mut f = sample();
    f.deploys.push(row);
    f.deploys.sort_by_key(|d| d.tick);
    let r = play(&f);
    let cast = r.deploys.iter().find(|d| d.tick == 700 && d.card.starts_with("GoblinBarrel")).expect("the cast is issued");
    assert!(cast.result.is_ok(), "the cast is taken: {cast:?}");
    let dummies = r.unmatched_sim.iter().filter(|(_, _, root)| root == "GoblinDummy").count();
    let barrels = r.unmatched_sim.iter().filter(|(_, _, root)| root == "GoblinBarrel").count();
    assert_eq!(dummies, 0, "a decoy dummy rooted as itself: {:?}", r.unmatched_sim);
    assert!(barrels >= 6, "vacuous: the barrel's Goblins and the decoy's dummies did not all stand ({barrels} rooted to it)");
}

/// THE CLIENT'S GENERATOR, RECORDED (`RngColumn::state_after`): a fixture's column is read under both clients' tails, the
/// 15.535.29 one and 160402017's (the same xorshift32: Oracle's 017 specials replay under it exactly), and refused under
/// any other algorithm or before its first frame. Plant: replay_rng_017_unread. A 16.635 column (the same generator) is read
/// only where it names the place its states were read at, 0xa4 (`RngColumn::place`). Plant: replay_rng_place_unread.
#[test]
fn the_017_clients_recorded_generator_is_read() {
    let placed = |algorithm: &str, place: Option<&str>| RngColumn {
        algorithm: algorithm.to_string(),
        first: [100, 7],
        changes: vec![[105, 9], [120, 11]],
        note: None,
        place: place.map(str::to_string),
    };
    let column = |algorithm: &str| placed(algorithm, None);
    for c in [column("client_xorshift32_v150535029"), column("client_xorshift32_v160402017"), placed("client_xorshift32_v160635007", Some("0xa4"))] {
        assert_eq!((c.state_after(99), c.state_after(100), c.state_after(110), c.state_after(130)), (None, Some(7), Some(9), Some(11)), "{}", c.algorithm);
    }
    assert_eq!(column("client_mt19937").state_after(110), None, "another algorithm is not the engine's");
    // THE 16.635 COLUMN needs its place (RNG_PLACE_REQUIRED): one without it, or read at +0xA0, holds the client's clock.
    // Plant: replay_rng_place_unread.
    assert_eq!(column("client_xorshift32_v160635007").state_after(110), None, "a 16.635 column without its place");
    assert_eq!(placed("client_xorshift32_v160635007", Some("0xa0")).state_after(110), None, "a 16.635 column read at 0xa0");
    assert_eq!(placed("client_xorshift32_v160635007", Some("0xA4")).state_after(110), Some(9), "the place's case does not matter");
}

/// THE DECK'S OWN LEVELS (`config_for_with`): each deck entry is at the level its card's plays recorded, a card with
/// none at the side mode, so a mode below one played card's floor no longer refuses the battle. Live
/// 20261007-004819-A: five Bats a deploy at level 10 made the mode, and its level-12 Little Prince (a Champion, levels
/// 11 to 16) refused the whole fixture. A recorded level the table does not load takes the mode, with a note.
/// Plant: replay_deck_levels_unread.
#[test]
fn each_deck_card_takes_its_own_recorded_level() {
    let level_of = |cfg: &royalesim::state::BattleConfig, n: &str| {
        let k = cfg.decks[0].iter().position(|d| d == n).unwrap_or_else(|| panic!("{n} is in the deck"));
        assert_eq!(cfg.deck_levels[0].len(), cfg.decks[0].len(), "one level per deck entry");
        cfg.deck_levels[0][k]
    };
    let mut f = sample();
    // Side 0's mode below the Epic floor (unified 6): the Prince and the Dark Prince, recorded at 11, do not load at 3.
    f.card_levels.get_mut("0").expect("side 0 levels").mode = Some(3);
    f.decks.get_mut("0").expect("side 0 deck").padding = ["HogRider", "RoyalHogs", "Zap", "Knight"].map(String::from).to_vec();
    let (cfg, _) = config_for(&f, common::cards()).expect("the fixture configures");
    assert_eq!((level_of(&cfg, "Prince"), level_of(&cfg, "DarkPrince"), level_of(&cfg, "Zap")), (11, 11, 3), "own levels; the mode for a card with none");
    royalesim::state::BattleState::try_new(0, cfg).expect("the deck gate takes the battle");
    let mut g = sample();
    g.card_levels.get_mut("0").expect("side 0 levels").per_card.insert("Prince".to_string(), 2);
    let (cfg, notes) = config_for(&g, common::cards()).expect("the fixture configures");
    assert_eq!(level_of(&cfg, "Prince"), 11, "a recorded level the Epic ladder does not hold takes the mode");
    assert!(notes.iter().any(|n| n.contains("Prince: level 2 does not load")), "{notes:?}");
}

/// A 15.535.29 CAPTURE REPLAYS ON THE MODELLED CLIENT'S MECHANICS: that client's own were removed (RoyaleSim 0.1.62,
/// src/removed_arms.rs), so a fixture naming it configures exactly as one naming no client, and its notes say so; a run
/// that overrides a key runs its override.
#[test]
fn a_15535_capture_replays_on_the_modelled_clients_mechanics() {
    use royalesim::state::DyingUnitVisibility;
    let none = std::collections::BTreeMap::new();
    let (plain, plain_notes) = config_for_with(&sample(), common::cards(), None, &none).unwrap();
    let mut old = sample();
    old.card_table = Some(CardTable { game_version: Some("15.535.29".to_string()) });
    let (cfg, notes) = config_for_with(&old, common::cards(), None, &none).unwrap();
    assert!(notes.iter().any(|n| n.contains("15.535.29") && n.contains(royalesim::removed_arms::ARMS_REMOVED_IN)), "{notes:?}");
    assert!(!plain_notes.iter().any(|n| n.contains("were removed")), "{plain_notes:?}");
    let mut a = serde_json::to_value(&cfg.calib).unwrap();
    let mut b = serde_json::to_value(&plain.calib).unwrap();
    // the capture's card values are its client's own (a_capture_runs_the_card_values_of_the_client_that_recorded_it)
    for v in [&mut a, &mut b] {
        v.as_object_mut().unwrap().remove("card_values");
    }
    assert_eq!(a, b, "a 15.535.29 capture's mechanics are not the ledger's");
    let mut ov = std::collections::BTreeMap::new();
    ov.insert("movement.DYING_UNIT_VISIBILITY".to_string(), "\"creation_order_before_victim\"".to_string());
    assert_eq!(
        config_for_with(&old, common::cards(), None, &ov).unwrap().0.calib.dying_unit_visibility,
        DyingUnitVisibility::CreationOrderBeforeVictim,
        "a run that overrides the key runs its override, whatever the fixture's client"
    );
}

/// A SIDE'S CROWN TOWER TROOP PAIRS AS ITS TOWER (harness.rs: a crown tower roots by its kind; the fixture's tower_troops,
/// BattleConfig::tower_troops): the sample replayed with side 0 fielding the Dagger Duchess has its two princess towers
/// paired with the truth's, made with the Duchess's record, and no tower unmatched on either side. Plant:
/// replay_tower_rooted_by_record (r62 item G; 41 live first divergences were the unpaired troop tower).
#[test]
fn a_tower_troops_towers_pair_with_the_truths_princess_towers() {
    let mut f = sample();
    f.tower_troops.insert("0".into(), Some("DaggerDuchess".into()));
    let r = play(&f);
    let towers: Vec<_> = r.pairs.iter().filter(|p| p.root == "PrincessTower" && p.side == 0).collect();
    assert_eq!(towers.len(), 2, "side 0's two princess towers paired: {:?}", r.pairs.iter().filter(|p| p.root.contains("Tower")).collect::<Vec<_>>());
    assert!(towers.iter().all(|p| p.sim_card == "DaggerDuchess"), "made with the Duchess's record: {towers:?}");
    assert!(r.unmatched_truth.iter().all(|(_, c)| !c.contains("Tower")), "no truth tower unmatched: {:?}", r.unmatched_truth);
    assert!(r.unmatched_sim.iter().all(|(_, _, c)| !c.contains("Tower") && c != "DaggerDuchess"), "no sim tower unmatched: {:?}", r.unmatched_sim);
}

/// A SIDE'S KING STANDS AT ITS OWN RECORDED LEVEL (harness.rs config_for_with, BattleConfig::king_level): the sample with
/// side 1's king tower recorded 2 levels above its tower level fields that king, and says so; side 0's, at its tower
/// level, takes none (client 16.402: 19 sides of the ob3 live set). Plant: replay_king_at_tower_level.
#[test]
fn a_side_s_king_is_at_its_recorded_level() {
    let mut f = sample();
    let k = f.towers.iter_mut().find(|t| t.side == 1 && t.slot == 0).expect("the sample records side 1's king");
    k.level += 2;
    let king = k.level;
    let (cfg, notes) = config_for(&f, common::cards()).expect("the config");
    assert_eq!(cfg.king_level, [None, Some(king)], "the kings' levels: {notes:?}");
    assert_eq!(cfg.tower_level[1], king - 2, "side 1's towers moved with the king");
    let note = format!("side 1 king tower at level {king} (towers {})", king - 2);
    assert!(notes.contains(&note), "the king's level not noted: {notes:?}");
}

/// A SIDE'S TOWER LEVEL WITH NO tower_level RECORDED IS ITS TOWERS' (harness.rs config_for_with): the sample with its
/// tower_level dropped and its cards moved to another level keeps its towers' recorded level, and says so. Oracle's 017
/// scenario fixtures carry no tower_level and record every tower at 11 while the il scenes play their cards at 16, so the
/// engine's towers fought at 16 (r62 item G). Plant: replay_tower_level_from_cards.
#[test]
fn a_missing_tower_level_is_read_from_the_recorded_towers() {
    let mut f = sample();
    let towers = f.towers.iter().find(|t| t.side == 0).map(|t| t.level).expect("the sample records side 0's towers");
    f.tower_level.clear();
    for cl in f.card_levels.values_mut() {
        cl.mode = cl.mode.map(|m| m + 1);
    }
    let r = play(&f);
    let note = format!("side 0 tower level {towers} read from its towers");
    assert!(r.level_deviations.contains(&note), "the towers' level read: {:?}", r.level_deviations);
}

/// A GROUP ROW SEEN AS ITS CENTROID IS PLAYED FROM ITS TILE (`observed_row`): the client lays a ring on the tap's tile and
/// then clamps and pushes its members, so a ring around their centroid misses (parity's r66 census of the ob5 live set:
/// 28 of 32 Skeletons centroid rows, their tile found by the snap 32 of 32). A single unit's centroid row stays observed,
/// as does a group's laid point. Plant: replay_group_centroid_resolved.
#[test]
fn a_group_centroid_row_is_played_from_its_tile() {
    let db = common::cards();
    let row = |card: &str, source: &str| -> Deploy {
        serde_json::from_str(&format!(
            r#"{{"tick": 185, "side": 1, "card": "{card}", "card_id": 26000010, "kind": "troop", "level": 11, "count": 1,
                "pos": [8499, 31000], "source": "{source}"}}"#
        ))
        .expect("a deploy parses")
    };
    assert!(!observed_row(&row("Skeletons", "centroid"), &db), "a group's centroid row is played from its tile");
    assert!(observed_row(&row("Knight", "centroid"), &db), "a single unit's centroid row stays observed");
    assert!(observed_row(&row("Skeletons", "laid_point"), &db), "a group's laid point stays observed");
}

/// A POOL MET ON ITS GROUP'S FRAME (harness.rs `pair_groups_hp_at`; liveplay-20261009-022011-A's Skeleton Army): two sim
/// members registered a tick before their truth group's first frame, crossing in that tick, pair by where they stand on the
/// frame; on their registration points alone they pair crosswise.
#[test]
fn a_pool_registered_a_tick_early_pairs_on_its_points_on_the_groups_frame() {
    let at = |x: i32, y: i32| Vec2::new(x * royalesim::fixed::SUBTILE_PER_MILLITILE, y * royalesim::fixed::SUBTILE_PER_MILLITILE);
    let (a, b) = (at(9000, 8000), at(9400, 8000));
    // the truth's first frame (tick 1143): member 0 on a, member 1 on b; the sim registered them on 1142 the other way round
    let truth = vec![(1143u32, vec![Some(a), Some(b)])];
    let sim = vec![(1142u32, vec![at(9350, 8000), at(9050, 8000)])];
    let on_1143 = |_: usize, si: usize, t: u32| -> Option<Vec2> { (t == 1143).then(|| [a, b][si]) };
    let pairs = |got: Vec<(usize, usize, usize, usize)>| -> Vec<(usize, usize)> {
        let mut m: Vec<(usize, usize)> = got.iter().map(|&(_, mi, _, si)| (mi, si)).collect();
        m.sort();
        m
    };
    assert_eq!(pairs(pair_groups_hp_at(&truth, &sim, &[], &[], PAIR_WINDOW_TICKS, &on_1143)), vec![(0, 0), (1, 1)], "on the frame's points");
    assert_eq!(pairs(pair_groups(&truth, &sim, PAIR_WINDOW_TICKS)), vec![(0, 1), (1, 0)], "on the registration points (the vacuity check)");
}

/// THE MEMBERS' TILE (`members_point`; Sim's r74 contract 8): on open ground, where the engine keeps the tap on its tile, a row
/// carrying members_tile is laid on it; without the field, on the tap's tile; where the engine relocates the tap (the own king's
/// tile under placement.TROOP_TOWER_TAPS = half_open_relocate), the field is not played. Plant: replay_members_tile_unread.
#[test]
fn a_members_tile_is_played_only_where_the_engine_keeps_the_tap_on_its_tile() {
    use royalesim::state::{BattleState, TapSnap, TroopTowerTaps};
    let k = royalesim::fixed::SUBTILE_PER_MILLITILE;
    let mut cfg = common::config();
    cfg.calib.placement_troop_tower_taps = TroopTowerTaps::HalfOpenRelocate;
    cfg.calib.placement_tap_snap = TapSnap::TileCentre;
    let db = common::cards();
    let s = BattleState::new(1, cfg);
    let row = |tap: [i32; 2], extra: &str| -> Deploy {
        serde_json::from_str(&format!(
            r#"{{"tick": 603, "side": 0, "card": "Skeletons", "card_id": 26000010, "kind": "troop", "level": 11, "count": 3,
                "pos": [{}, {}], "source": "tap_tile", "tap": {{"tick": 577, "native": [{}, {}], "cycled": true}}{extra}}}"#,
            tap[0], tap[1], tap[0], tap[1]
        ))
        .expect("a deploy parses")
    };
    let tile_x = |p: Vec2| (p.x / k).div_euclid(1000);
    let open = resolve_on_board(&s, &db, &row([9500, 8500], r#", "members_tile": [11500, 8500]"#)).expect("Skeletons load");
    assert_eq!(tile_x(open), 11, "open ground: the members' tile is not played ({open:?})");
    let bare = resolve_on_board(&s, &db, &row([9500, 8500], "")).expect("Skeletons load");
    assert_eq!(tile_x(bare), 9, "no members' tile: the tap's tile ({bare:?})");
    let king = resolve_on_board(&s, &db, &row([8500, 1500], r#", "members_tile": [12500, 4500]"#)).expect("Skeletons load");
    let king_bare = resolve_on_board(&s, &db, &row([8500, 1500], "")).expect("Skeletons load");
    assert_eq!(king, king_bare, "a relocated tap: the members' tile was played over the engine's relocation");
}

/// THE TRUTH'S UNREAD HP (`hp_read`; Sim's r74 contract 4): -1 on an entity with hitpoints is not read; a value, and -1 on
/// an entity with none (max hp below 0), are. The committed sample carries no unread frame. Plant: replay_scores_unread_hp.
#[test]
fn an_hp_of_minus_one_on_a_unit_with_hitpoints_is_not_scored() {
    assert!(!hp_read(-1, 400), "an overheal's -1 was read");
    assert!(hp_read(0, 400) && hp_read(399, 400), "a value was not read");
    assert!(hp_read(-1, -1), "a dummy's -1 (no hitpoints) was not read");
    let r = play(&sample());
    assert_eq!(r.score.hp_unread, 0, "the sample's frames are all read");
}

/// THE RNG COLUMN'S BUILDS (Sim's r74 contract 11): a fixture's rng written by client 160402012 or 160402020 is read, as
/// 160402017's is; another algorithm is not.
#[test]
fn the_rng_column_of_the_current_builds_is_read() {
    for build in ["160402012", "160402017", "160402020"] {
        let c: RngColumn = serde_json::from_str(&format!(r#"{{"algorithm": "client_xorshift32_v{build}", "first": [10, 12345]}}"#)).expect("a column parses");
        assert_eq!(c.state_after(10), Some(12345), "build {build}: the column not read");
    }
    let c: RngColumn = serde_json::from_str(r#"{"algorithm": "client_lcg_v160402020", "first": [10, 12345]}"#).expect("a column parses");
    assert_eq!(c.state_after(10), None, "another algorithm was read");
}

/// A GROUP SMALLER THAN ITS POOL takes its nearest members on its frame (liveplay-20261007-010559-A: a Goblin Giant on the back
/// row, its two Spear Goblins first seen apart on 306 and 312). Plant: replay_pool_members_by_order.
#[test]
fn a_group_smaller_than_its_pool_takes_its_nearest_members_on_its_frame() {
    let at = |x: i32, y: i32| Vec2::new(x * royalesim::fixed::SUBTILE_PER_MILLITILE, y * royalesim::fixed::SUBTILE_PER_MILLITILE);
    let truth = vec![(285u32, vec![Some(at(9500, 500))]), (306, vec![Some(at(8720, 197))]), (312, vec![Some(at(9499, 2))])];
    let sim = vec![(285u32, vec![at(9500, 500), at(9851, -328), at(9163, -334)])];
    let on = |_: usize, si: usize, t: u32| -> Option<Vec2> {
        match (si, t) {
            (1, 306) => Some(at(9211, -286)),
            (1, 312) => Some(at(9499, 2)),
            (2, 306) => Some(at(8720, 197)),
            (2, 312) => Some(at(9008, 485)),
            _ => None,
        }
    };
    let th = vec![vec![Some(3414)], vec![Some(146)], vec![Some(146)]];
    let sh = vec![vec![3414, 146, 146]];
    let got = pair_groups_hp_at(&truth, &sim, &th, &sh, PAIR_WINDOW_TICKS, &on);
    assert!(got.contains(&(0, 0, 0, 0)), "the carrier with the carrier: {got:?}");
    assert!(got.contains(&(1, 0, 0, 2)), "the 306 rider with the member standing on its point on 306: {got:?}");
    assert!(got.contains(&(2, 0, 0, 1)), "the 312 rider with the other: {got:?}");
}

/// A UNIT OFF THE ARENA IS UNSEEN (`off_arena`; liveplay-20261007-010559-A: a Goblin Giant on the back row's tile, its riders
/// 828 behind it, first seen on the tick each enters the arena): the predicate, and the scene is real. Plant:
/// replay_scores_off_arena_frames.
#[test]
fn a_rider_off_the_arena_is_unobserved_before_its_first_frame() {
    use royalesim::state::BattleState;
    use royalesim::Team;
    let n = |x: i32, y: i32| Vec2::new(x * royalesim::fixed::SUBTILE_PER_MILLITILE, y * royalesim::fixed::SUBTILE_PER_MILLITILE);
    let s0 = BattleState::new(0, common::config());
    assert!(off_arena(s0.arena(), n(9851, -328)) && off_arena(s0.arena(), n(9163, -334)), "a point below the arena reads on it");
    assert!(!off_arena(s0.arena(), n(9499, 2)) && !off_arena(s0.arena(), n(8720, 197)), "a point on the arena reads off it");
    let mut s = BattleState::new(0, common::config());
    s.spawn_unit(Team::Blue, "GoblinGiant", n(9500, 500), None).expect("the back-row play");
    s.tick();
    let riders: Vec<Vec2> = s.entities().filter(|e| e.card == "SpearGoblinGiant").map(|e| e.pos).collect();
    assert_eq!(riders.len(), 2, "the Goblin Giant's two riders");
    assert!(riders.iter().all(|p| off_arena(s.arena(), *p)), "vacuous: the riders stand on the arena: {riders:?}");
}

/// The first `k` frames of an RLE column dropped.
fn drop_front(col: &mut Vec<serde_json::Value>, mut k: u64) {
    while k > 0 {
        let run = col[1].as_u64().expect("an RLE run");
        if run > k {
            col[1] = serde_json::json!(run - k);
            k = 0;
        } else {
            col.drain(0..2);
            k -= run;
        }
    }
}

/// A GROUP THE CAPTURE SHOWS LATE (Deploy::first_seen; the maker's 'the capture shows the group from N'): the sample's Giant
/// (row 1329, key 15) cut to its frames from the sixth on. Marked first_seen, its five earlier frames are unobserved (the
/// score as the sample's, no divergence before its first sight); unmarked (the vacuity check), they are scored as alive in the
/// sim only and raise the battle's first divergence on 1329. Plant: replay_scores_unseen_frames.
#[test]
fn a_member_shown_late_is_scored_from_its_first_seen_frame() {
    let base = play(&sample());
    let late = |mark: bool| -> (Report, u32, u32) {
        let mut f = sample();
        let i = f.deploys.iter().position(|d| d.card.as_deref() == Some("Giant")).expect("the sample's Giant row");
        let key = f.deploys[i].keys[0];
        let tick = f.deploys[i].tick;
        let truth = f.truth.as_mut().expect("the sample's truth");
        let ticks = truth.ticks.clone();
        let e = truth.entities.iter_mut().find(|e| e.key == key).expect("the Giant's truth");
        assert_eq!(ticks[e.t0], tick, "vacuous: the Giant is not seen on its tick");
        for col in [&mut e.x, &mut e.y, &mut e.hp, &mut e.target, &mut e.path_n, &mut e.state] {
            drop_front(col, 5);
        }
        e.t0 += 5;
        e.n -= 5;
        let seen = ticks[e.t0];
        f.deploys[i].first_seen = Some(if mark { seen } else { tick });
        (play(&f), tick, seen)
    };
    let (r, _, seen) = late(true);
    assert_eq!(r.score.alive_mismatch, base.score.alive_mismatch, "the unseen frames were scored");
    assert!(r.unseen_frames >= 5, "the unseen frames not counted: {}", r.unseen_frames);
    assert!(r.first_divergence.as_ref().map_or(true, |d| d.tick >= seen), "a divergence before the first sight: {:?}", r.first_divergence);
    let (v, tick, _) = late(false);
    assert_eq!(v.score.alive_mismatch, base.score.alive_mismatch + 5, "vacuous: unmarked, the five frames are not scored");
    assert_eq!(v.first_divergence.as_ref().map(|d| d.tick), Some(tick), "vacuous: unmarked, no divergence on the spawn tick");
}

/// harness.SAME_TICK_PLAY_ORDER (parity r80, live13: side 1's plays first on 35 of the 119 two-sided ticks, by the truth's keys).
/// Plant: replay_same_tick_rows_by_row_order.
#[test]
fn a_ticks_plays_are_issued_in_the_truths_key_order() {
    let row = |side: i32, card: &str, kind: &str, keys: &[i64]| -> Deploy {
        serde_json::from_str(&format!(
            r#"{{"tick": 204, "side": {side}, "card": "{card}", "card_id": 0, "kind": "{kind}", "level": 11, "count": 1, "keys": {keys:?}, "pos": [1500, 14500], "source": "tile_centre"}}"#
        ))
        .expect("a deploy parses")
    };
    let rows = [row(0, "HogRider", "troop", &[12]), row(1, "Bats", "troop", &[7, 8, 9, 10, 11])];
    let mut list: Vec<(usize, &Deploy)> = rows.iter().enumerate().collect();
    same_tick_issue_order(&mut list);
    assert_eq!(list.iter().map(|(i, _)| *i).collect::<Vec<_>>(), vec![1, 0], "the Bats (keys 7..11) go down before the Hog Rider (key 12)");
    let rows = [row(0, "Zap", "spell", &[]), row(0, "Knight", "troop", &[20]), row(1, "Knight", "troop", &[19])];
    let mut list: Vec<(usize, &Deploy)> = rows.iter().enumerate().collect();
    same_tick_issue_order(&mut list);
    assert_eq!(list.iter().map(|(i, _)| *i).collect::<Vec<_>>(), vec![0, 2, 1], "a keyless spell keeps its slot");
}

/// harness.EVO_UNIT_ROOT = source_card (parity r85, live14: 4 of 4 Evo Mortar Goblins landing after their Mortar's death were
/// unpaired beside the engine's own): a unit an evo form names roots to the form by its own source card (tests/evo_mortar.rs:
/// a shell in flight at the Mortar's death still puts its Goblin down with the form as its source); a unit whose source is
/// another card (a Goblin Drill's Goblin) does not. Plant: replay_evo_unit_source_unread.
#[test]
fn an_evo_units_source_card_roots_it_to_its_form() {
    let db = common::cards();
    let form = db.index("Mortar_EV1").expect("the Evo Mortar's card");
    let drill = db.index("GoblinDrill").expect("the Goblin Drill's card");
    assert!(evo_unit_roots_by_source(&[form], form), "a Goblin whose source is the Evo Mortar is not rooted to it");
    assert!(!evo_unit_roots_by_source(&[form], drill), "a Goblin Drill's Goblin was rooted to the Evo Mortar");
}
