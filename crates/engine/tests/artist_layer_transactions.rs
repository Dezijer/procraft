// Original downstream functional regression suite.
// SPDX-License-Identifier: LicenseRef-Dezijer-Fork-Only
// Ordinary layer-panel operations on synthetic local drawings. No malformed inputs.
use procraft_engine::document::{Document, Landing, LayerId, LayerKind, Place};
use std::collections::HashSet;

fn ids(d: &Document) -> HashSet<LayerId> {
    d.layer_ids().collect()
}

fn assert_layers_sound(d: &Document, context: &str) {
    let all = ids(d);
    assert_eq!(all.len(), d.layers().len(), "{context}: duplicate layer ID");
    assert!(d.layer(d.current()).is_some(), "{context}: missing current layer");
    assert!(d.layers().iter().any(|layer| layer.kind == LayerKind::Paint), "{context}: no painting layer");
    assert!(d.picked().iter().all(|p| all.contains(p) && *p != d.current()), "{context}: bad selection");
    for (index, layer) in d.layers().iter().enumerate() {
        if layer.kind == LayerKind::Mask {
            assert!(index > 0, "{context}: mask below its owner");
            let owner = d.layers().get(index - 1);
            assert_eq!(layer.parent, owner.map(|l| l.id), "{context}: mask not next to owner");
            assert_eq!(owner.map(|l| l.kind), Some(LayerKind::Paint), "{context}: mask owner isn't paint");
            assert_eq!(owner.and_then(|l| d.mask_of(l.id)), Some(layer.id), "{context}: mask lookup");
        } else if let Some(p) = layer.parent {
            assert_eq!(d.layer(p).map(|g| g.kind), Some(LayerKind::Group), "{context}: invalid parent");
        }
        let mut seen = HashSet::from([layer.id]);
        let mut parent = d.group_of(layer.id);
        while let Some(p) = parent {
            assert!(seen.insert(p), "{context}: group cycle");
            parent = d.group_of(p);
        }
        if layer.kind == LayerKind::Group {
            let contents = d.contents(layer.id);
            assert!(contents.len() <= index, "{context}: group descendants after header");
            assert!(
                d.layers()
                    .get(index - contents.len()..index)
                    .is_some_and(|layers| layers.iter().map(|l| l.id).eq(contents)),
                "{context}: group subtree split"
            );
        }
        if layer.clipped {
            assert!(d.can_clip(layer.id), "{context}: clipped layer {:?} has no valid base", layer.id);
            assert!(d.clip_base(layer.id).is_some(), "{context}: clipped layer {:?} has no resolved base", layer.id);
        }
    }
}

fn reopen(d: &Document) -> serde_json::Result<Document> {
    serde_json::from_slice::<Document>(&serde_json::to_vec(d)?).map(Document::repaired)
}

#[test]
fn combine_down_does_not_leave_an_outside_layer_clipped_to_a_group() {
    let mut d = Document::new(64, 64);
    let lower = d.current();
    let middle = d.add_layer();
    let upper = d.add_layer();
    assert!(d.set_clipped(middle, true));
    assert!(d.set_clipped(upper, true));
    assert_eq!(d.clip_base(upper), Some(lower));
    let group = d.combine_down(middle).unwrap();
    assert_eq!(d.members(Some(group)), [lower, middle]);
    assert!(d.layer(middle).unwrap().clipped, "valid internal clipping must remain");
    assert_eq!(d.clip_base(middle), Some(lower));
    assert!(!d.can_clip(upper));
    assert!(!d.layer(upper).unwrap().clipped, "ordinary Combine Down must update the former clipping mask");
    assert_eq!(
        reopen(&d).expect("serialize and reopen the document").layers(),
        d.layers(),
        "saving and opening must not alter the clipping flag"
    );
}

#[test]
fn combining_into_an_existing_group_updates_the_layer_above() {
    let mut d = Document::new(64, 64);
    let a = d.current();
    let b = d.add_layer();
    let group = d.combine_down(b).unwrap();
    assert!(d.set_current(group));
    let middle = d.add_layer();
    let upper = d.add_layer();
    assert!(d.set_clipped(upper, true));
    assert_eq!(d.clip_base(upper), Some(middle));
    assert_eq!(d.combine_down(middle), Some(group));
    assert_eq!(d.members(Some(group)), [a, b, middle]);
    assert!(!d.can_clip(upper));
    assert!(!d.layer(upper).unwrap().clipped, "an outside clipping mask now sits above a group");
    assert_eq!(reopen(&d).expect("serialize and reopen the document").layers(), d.layers());
}

// Fixed seed generator of ordinary, supported artist actions. Bounded layer count and iteration count.
struct Actions(u64);
impl Actions {
    fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
    }
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize % n.max(1)
    }
}

fn check_copy_pairs(
    before: &Document,
    after: &Document,
    originals: &[LayerId],
    pairs: &[(LayerId, LayerId)],
    context: &str,
) -> Result<(), String> {
    let expected: HashSet<_> = originals.iter().copied().collect();
    let from: HashSet<_> = pairs.iter().map(|&(old, _)| old).collect();
    let to: HashSet<_> = pairs.iter().map(|&(_, new)| new).collect();
    assert_eq!(from, expected, "{context}: missing or unexpected original in renderer copy map");
    assert_eq!(to.len(), pairs.len(), "{context}: duplicate copy ID");
    for &(old, new) in pairs {
        let a = before.layer(old).ok_or_else(|| format!("{context}: original layer missing"))?;
        let b = after.layer(new).ok_or_else(|| format!("{context}: copied layer missing"))?;
        assert_eq!(a.kind, b.kind, "{context}: copied wrong kind");
        assert_eq!(a.name, b.name, "{context}: copied wrong layer");
        assert!(!b.reference, "{context}: duplicate reference layer");
        assert!(!ids(before).contains(&new), "{context}: copied over original ID");
    }
    Ok(())
}

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn check_layer_transactions(with_adjustments: bool) -> TestResult {
    let mut accepted = 0usize;
    const SEEDS: u64 = 80;
    const STEPS: usize = 180;
    const MAX_ROWS: usize = 36;
    for seed in 0..SEEDS {
        let mut dice = Actions::new(seed);
        let mut d = Document::new(64, 64);
        for step in 0..STEPS {
            let before = d.clone();
            let rows: Vec<_> = d.layer_ids().collect();
            let any = *rows
                .get(dice.next(rows.len()))
                .ok_or_else(|| format!("seed {seed} step {step}: no layer to select"))?;
            let other = *rows
                .get(dice.next(rows.len()))
                .ok_or_else(|| format!("seed {seed} step {step}: no second layer to select"))?;
            let place = match dice.next(4) {
                0 => Place::Above(other),
                1 => Place::Below(other),
                2 => Place::Onto(other),
                _ => Place::Bottom,
            };
            let mut action = dice.next(if with_adjustments { 19 } else { 17 });
            if rows.len() > MAX_ROWS {
                action = *[5, 7, 13, 14].get(dice.next(4)).ok_or("bounded removal action not found")?;
            }
            let context = format!("seed {seed} step {step} action {action}");
            match action {
                0 if d.has_room(1) => {
                    d.add_layer();
                }
                1 if d.has_room(1) => {
                    d.add_mask(any);
                }
                2 => {
                    if d.combine_down(any).is_some() {
                        assert!(ids(&before).is_subset(&ids(&d)), "{context}: group action lost a layer");
                    }
                }
                3 => {
                    d.set_current(any);
                }
                4 if rows.len() * 2 <= MAX_ROWS => {
                    let originals: Vec<_> = d
                        .items_layers(&[any])
                        .into_iter()
                        .filter(|l| l.kind != LayerKind::Group)
                        .map(|l| l.id)
                        .collect();
                    if d.has_room(originals.len())
                        && let Some((_, pairs)) = d.duplicate(any)
                    {
                        check_copy_pairs(&before, &d, &originals, &pairs, &context)?;
                    }
                }
                5 => {
                    d.delete_layer(any);
                }
                6 => {
                    if d.move_to(any, place) {
                        assert!(ids(&before).is_subset(&ids(&d)), "{context}: moving a row lost content");
                    }
                }
                7 => {
                    d.ungroup(any);
                }
                8 => {
                    d.set_clipped(any, dice.next(2) == 0);
                }
                9 => {
                    d.choose_between(any, other);
                    let selected = ids(&d);
                    if d.group_chosen().is_some() {
                        assert!(selected.is_subset(&ids(&d)), "{context}: grouping selected rows lost content");
                    }
                }
                10 if rows.len() * 2 <= MAX_ROWS => {
                    d.choose_between(any, other);
                    let originals: Vec<_> = d
                        .items_layers(&d.chosen())
                        .into_iter()
                        .filter(|l| l.kind != LayerKind::Group)
                        .map(|l| l.id)
                        .collect();
                    if d.has_room(originals.len())
                        && let Some(pairs) = d.duplicate_chosen()
                    {
                        check_copy_pairs(&before, &d, &originals, &pairs, &context)?;
                    }
                }
                11 => {
                    d.choose_between(any, other);
                    let selected = ids(&d);
                    if d.move_chosen_to(place) {
                        assert!(selected.is_subset(&ids(&d)), "{context}: moving chosen rows lost content");
                    }
                }
                12 if rows.len() * 2 <= MAX_ROWS => {
                    let originals = d.items_layers(&[any]);
                    if d.has_room(originals.iter().filter(|l| l.kind != LayerKind::Group).count())
                        && let Some(pairs) = d.insert_copies(&originals, Landing::Row(place))
                    {
                        assert_eq!(pairs.len(), originals.len(), "{context}: cross/paste layer copy map incomplete");
                        assert!(ids(&before).is_subset(&ids(&d)), "{context}: copying removed original");
                        let expected: Vec<_> = originals.iter().map(|l| l.id).collect();
                        check_copy_pairs(&before, &d, &expected, &pairs, &context)?;
                    }
                }
                13 => {
                    d.flatten(any);
                }
                14 => {
                    d.choose_between(any, other);
                    d.delete_chosen();
                }
                15 => {
                    // Normal Merge Down metadata phase: only where a merge is actually available.
                    if d.merge_target(any).is_some() {
                        d.finish_merge_down(any);
                    }
                }
                16 => {
                    d.set_visible(any, dice.next(2) == 0);
                    d.set_opacity(any, dice.next(101) as f32 / 100.0);
                    d.set_reference(any, dice.next(2) == 0);
                }
                17 if with_adjustments && d.has_room(1) => {
                    d.set_current(any);
                    add_adjustment(&mut d);
                }
                18 if with_adjustments => {
                    d.set_clipped(any, dice.next(2) == 0);
                }
                _ => {}
            }
            if d != before {
                accepted += 1;
            }
            assert_layers_sound(&d, &context);
            if step % 6 == 0 {
                let reopened = reopen(&d)?;
                assert_layers_sound(&reopened, &context);
                assert_eq!(reopened.layers(), d.layers(), "{context}: normal save/reopen changed layer metadata");
                assert_eq!(reopened.current(), d.current(), "{context}: current row changed on reopen");
            }
        }
    }
    eprintln!(
        "{} ordinary bounded layer transactions, {accepted} changed document state (adjustment layers: {with_adjustments})",
        SEEDS as usize * STEPS
    );
    assert!(accepted > SEEDS as usize * STEPS / 3);
    Ok(())
}

#[test]
fn ordinary_layer_panel_transactions_preserve_structure_and_reopen() -> TestResult {
    check_layer_transactions(false)
}

#[test]
fn ordinary_adjustment_layer_transactions_preserve_structure_and_reopen() -> TestResult {
    check_layer_transactions(true)
}

fn add_adjustment(d: &mut Document) -> LayerId {
    let filter = procraft_engine::document::LayerFilter::new("org.example.adjustment", []);
    d.add_filter_layer(filter, "Adjustment")
}

#[test]
fn disabling_clipping_on_adjustment_updates_paint_above() {
    let mut d = Document::new(64, 64);
    let base = d.current();
    let adjustment = add_adjustment(&mut d);
    assert!(d.set_clipped(adjustment, true));
    let paint = d.add_layer();
    assert!(d.set_clipped(paint, true));
    assert_eq!(d.clip_base(paint), Some(base));
    assert!(d.set_clipped(adjustment, false));
    assert!(!d.can_clip(paint));
    assert!(!d.layer(paint).unwrap().clipped, "clipping above an unclipped adjustment is not supported");
    assert_eq!(reopen(&d).expect("serialize and reopen the document").layers(), d.layers());
}

#[test]
fn deleting_the_adjustment_chain_base_repairs_clipping_in_one_pass() {
    let mut d = Document::new(64, 64);
    let base = d.current();
    let a = add_adjustment(&mut d);
    assert!(d.set_clipped(a, true));
    let b = add_adjustment(&mut d);
    assert!(d.set_clipped(b, true));
    let paint = d.add_layer();
    assert!(d.set_clipped(paint, true));
    assert_eq!(d.clip_base(paint), Some(base));
    assert!(d.delete_layer(base));
    assert_layers_sound(&d, "after deleting adjustment chain base");
    assert!(!d.layer(b).unwrap().clipped);
    assert!(!d.layer(paint).unwrap().clipped);
    assert_eq!(reopen(&d).expect("serialize and reopen the document").layers(), d.layers());
}

#[test]
fn inserting_an_unclipped_adjustment_updates_the_layer_above() {
    let mut d = Document::new(64, 64);
    let base = d.current();
    let paint = d.add_layer();
    assert!(d.set_clipped(paint, true));
    assert!(d.set_current(base));
    let adjustment = add_adjustment(&mut d);
    assert_eq!(d.below(paint), Some(adjustment));
    assert!(!d.can_clip(paint));
    assert!(!d.layer(paint).unwrap().clipped);
    assert_eq!(reopen(&d).expect("serialize and reopen the document").layers(), d.layers());
}

#[test]
fn valid_adjustment_chain_is_kept_when_grouping_unrelated_layers() {
    let mut d = Document::new(64, 64);
    let base = d.current();
    let a = add_adjustment(&mut d);
    assert!(d.set_clipped(a, true));
    let b = add_adjustment(&mut d);
    assert!(d.set_clipped(b, true));
    let paint = d.add_layer();
    assert!(d.set_clipped(paint, true));
    let lower = d.add_layer();
    let upper = d.add_layer();
    assert!(d.combine_down(upper).is_some());
    for id in [a, b, paint] {
        assert!(d.layer(id).unwrap().clipped);
        assert_eq!(d.clip_base(id), Some(base));
    }
    assert!(d.delete_layer(lower));
    for id in [a, b, paint] {
        assert!(d.layer(id).unwrap().clipped);
        assert_eq!(d.clip_base(id), Some(base));
    }
    assert_layers_sound(&d, "after unrelated group editing");
    assert_eq!(reopen(&d).expect("serialize and reopen the document").layers(), d.layers());
}
