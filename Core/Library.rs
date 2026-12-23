#[path = "Levels.rs"]
pub mod levels;
#[path = "Lore.rs"]
pub mod lore;
#[path = "Mathematics.rs"]
pub mod math;
#[path = "Protocol.rs"]
pub mod proto;
#[path = "Simulation.rs"]
pub mod sim;
#[path = "World_Generator.rs"]
pub mod world;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proto::{Difficulty, EntityAiState, EntityKind, GameMode, HazmatColor, PlayerInput};
    use crate::world::{
        generate_chunk, BiomeId, ChunkCoord, WorldCache, CELL_SIZE, CHUNK_SIZE, PLAYER_RADIUS,
    };

    #[test]
    fn infinite_chunk_edges_align_seamlessly() {
        let seed = 4815162342u64;
        for cz in -3..=3 {
            for cx in -3..=3 {
                let a = generate_chunk(seed, ChunkCoord { cx, cz }, None);
                let b_east = generate_chunk(seed, ChunkCoord { cx: cx + 1, cz }, None);
                let b_south = generate_chunk(seed, ChunkCoord { cx, cz: cz + 1 }, None);

                let mut east_openings = 0;
                for z in 0..CHUNK_SIZE {
                    let ta = a.tile(CHUNK_SIZE - 1, z).is_solid();
                    let tb = b_east.tile(0, z).is_solid();
                    assert_eq!(ta, tb, "east-west seam mismatch at ({cx},{cz}) z={z}");
                    if !ta {
                        east_openings += 1;
                    }
                }
                assert!(east_openings >= 4, "chunk ({cx},{cz}) east border lacks openings");

                let mut south_openings = 0;
                for x in 0..CHUNK_SIZE {
                    let ta = a.tile(x, CHUNK_SIZE - 1).is_solid();
                    let tb = b_south.tile(x, 0).is_solid();
                    assert_eq!(ta, tb, "north-south seam mismatch at ({cx},{cz}) x={x}");
                    if !ta {
                        south_openings += 1;
                    }
                }
                assert!(south_openings >= 4, "chunk ({cx},{cz}) south border lacks openings");
            }
        }
    }

    #[test]
    fn all_25_canonical_levels_generate_cleanly_and_seamlessly() {
        assert_eq!(BiomeId::ALL.len(), 25);
        assert_eq!(levels::LEVEL_SPECS.len(), 25);

        let seed = 202699u64;
        for &biome in &BiomeId::ALL {
            let spec = biome.spec();
            assert_eq!(spec.biome, biome);
            assert!(!spec.name_tr.is_empty() && !spec.name_en.is_empty());
            assert!(!spec.rule_tr.is_empty() && !spec.rule_en.is_empty());

            // Verify infinite border matching when locked to each of the 25 levels!
            let c00 = generate_chunk(seed, ChunkCoord { cx: 0, cz: 0 }, Some(biome));
            let c10 = generate_chunk(seed, ChunkCoord { cx: 1, cz: 0 }, Some(biome));
            let c01 = generate_chunk(seed, ChunkCoord { cx: 0, cz: 1 }, Some(biome));
            assert_eq!(c00.biome, biome);
            assert!(!c00.lights.is_empty() || biome == BiomeId::Level6LightsOut);
            for i in 0..CHUNK_SIZE {
                assert_eq!(c00.tile(CHUNK_SIZE - 1, i).is_solid(), c10.tile(0, i).is_solid());
                assert_eq!(c00.tile(i, CHUNK_SIZE - 1).is_solid(), c01.tile(i, 0).is_solid());
            }
            // Verify spawn center (8,8) is walkable.
            assert!(!c00.tile(8, 8).is_solid(), "spawn blocked on {:?}", biome);
        }
    }

    #[test]
    fn origin_is_level0_and_many_biomes_exist_across_infinite_world() {
        let seed = 133799u64;
        let origin = generate_chunk(seed, ChunkCoord { cx: 0, cz: 0 }, None);
        assert_eq!(origin.biome, BiomeId::Level0Lobby);

        let mut seen = std::collections::HashSet::new();
        for cz in -24..=24 {
            for cx in -24..=24 {
                let c = generate_chunk(seed, ChunkCoord { cx, cz }, None);
                seen.insert(c.biome);
            }
        }
        assert!(seen.len() >= 20, "expected >= 20 distinct biomes across infinite grid, got {}", seen.len());
    }

    #[test]
    fn spawn_point_is_always_free_and_collision_stops_walls() {
        let mut cache = WorldCache::new(42, None, 32);
        for slot in 0..8 {
            let (sx, sz) = cache.spawn_point(slot);
            assert!(
                !cache.collides_circle(sx, sz, PLAYER_RADIUS * 0.9),
                "slot {slot} spawned inside wall"
            );
        }
        let (x, z) = cache.resolve_move(-5000.0 * CELL_SIZE, 3200.0 * CELL_SIZE, 1.0, -1.0, PLAYER_RADIUS);
        assert!(x.is_finite() && z.is_finite());
    }

    #[test]
    fn sim_player_flare_smiler_retreat_and_all_6_entities() {
        let mut sim = sim::MatchSimulation::new(777, Some(BiomeId::Level0Lobby), GameMode::Endless, Difficulty::Normal);
        sim.add_player(1, "Kaan".into(), HazmatColor::HazardYellow);
        let p0 = sim.player_state(1).unwrap().clone();
        assert!(p0.glowsticks >= 1);

        let eid = sim.spawn_entity_at(EntityKind::Smiler, p0.x, p0.z - 6.0, EntityAiState::Patrol);
        assert_eq!(eid, 1);
        sim.spawn_entity_at(EntityKind::Hound, p0.x + 8.0, p0.z + 8.0, EntityAiState::Patrol);
        sim.spawn_entity_at(EntityKind::Partygoer, p0.x - 8.0, p0.z + 8.0, EntityAiState::Patrol);
        sim.spawn_entity_at(EntityKind::SkinStealer, p0.x + 12.0, p0.z - 6.0, EntityAiState::Patrol);
        sim.spawn_entity_at(EntityKind::PlushDino, p0.x + 2.5, p0.z, EntityAiState::Patrol);

        sim.apply_input(
            1,
            PlayerInput {
                seq: 2,
                drop_flare: true,
                yaw: 0.0,
                pitch: 0.0,
                ..Default::default()
            },
        );
        sim.step(0.05);
        let snap = sim.build_snapshot();
        assert_eq!(snap.flares.len(), 1);
        assert_eq!(snap.entities.len(), 5);
        assert_eq!(snap.entities[0].state, EntityAiState::Retreat);
    }

    #[test]
    fn jump_arc_stamina_cost_and_landing_dip() {
        // Poolrooms has a 4.8m ceiling so the full ~1.29m jump arc runs unobstructed.
        let mut sim = sim::MatchSimulation::new(101, Some(BiomeId::Poolrooms), GameMode::Endless, Difficulty::Normal);
        sim.add_player(1, "Ada".into(), HazmatColor::HazardYellow);

        let dt = 1.0 / 60.0;
        let st_before = sim.player_state(1).unwrap().stamina;
        sim.trigger_jump(1);
        sim.step(dt);

        let loc0 = sim.player_locomotion(1);
        assert!(loc0.just_jumped);
        assert!(!loc0.grounded);
        assert!(loc0.foot_y > 0.0);
        assert!(loc0.vy > 6.5);
        let st_after = sim.player_state(1).unwrap().stamina;
        assert!(
            st_after < st_before - 9.0,
            "expected ~10.0 stamina jump cost (before={st_before}, after={st_after})"
        );

        let mut peak_foot_y = loc0.foot_y;
        let mut landed = false;
        let mut land_impact = 0.0;
        let mut initial_dip = 0.0;
        for _ in 0..80 {
            sim.step(dt);
            let loc = sim.player_locomotion(1);
            assert!(!loc.just_jumped, "just_jumped edge flag must clear after one step");
            if loc.foot_y > peak_foot_y {
                peak_foot_y = loc.foot_y;
            }
            if loc.just_landed_impact > 0.0 {
                landed = true;
                land_impact = loc.just_landed_impact;
                initial_dip = loc.land_dip;
                assert!(loc.grounded);
                assert_eq!(loc.foot_y, 0.0);
                break;
            }
        }
        assert!(landed, "player should land within ~1.3s");
        assert!(
            (1.15..=1.35).contains(&peak_foot_y),
            "expected ~1.29m peak height in tall Poolrooms, got {peak_foot_y}"
        );
        assert!(land_impact > 6.5, "expected meaningful landing impact speed, got {land_impact}");
        assert!(
            (0.08..=0.18).contains(&initial_dip),
            "expected clamped landing compression dip, got {initial_dip}"
        );

        // Landing dip recovers smoothly back to 0, and eye height equals foot_y + eye_height - land_dip.
        let p_land = sim.player_state(1).unwrap();
        assert!(p_land.y < 1.66, "eye height should dip on landing, got {}", p_land.y);
        for _ in 0..45 {
            sim.step(dt);
        }
        let loc_settled = sim.player_locomotion(1);
        assert!(loc_settled.land_dip < 0.01, "land dip should recover, got {}", loc_settled.land_dip);
        assert!((sim.player_state(1).unwrap().y - 1.66).abs() < 0.015);
    }

    #[test]
    fn low_stamina_hop_uses_reduced_velocity_and_does_not_block_jump() {
        let mut sim = sim::MatchSimulation::new(202, Some(BiomeId::Poolrooms), GameMode::Endless, Difficulty::Normal);
        sim.add_player(1, "Deniz".into(), HazmatColor::DeepTeal);
        sim.set_stamina_for_test(1, 5.0);

        let dt = 1.0 / 60.0;
        sim.trigger_jump(1);
        sim.step(dt);
        let loc = sim.player_locomotion(1);
        assert!(loc.just_jumped);
        assert!(!loc.grounded);
        assert!(
            (5.0..=5.7).contains(&loc.vy),
            "expected low-stamina ~5.6 m/s hop velocity, got {}",
            loc.vy
        );

        let mut peak = loc.foot_y;
        for _ in 0..60 {
            sim.step(dt);
            let l = sim.player_locomotion(1);
            peak = peak.max(l.foot_y);
            if l.grounded {
                break;
            }
        }
        assert!(
            (0.60..=0.80).contains(&peak),
            "expected ~0.73m low-stamina hop peak, got {peak}"
        );
    }

    #[test]
    fn coyote_time_grace_and_pre_landing_jump_buffer() {
        let mut sim = sim::MatchSimulation::new(303, Some(BiomeId::Poolrooms), GameMode::Endless, Difficulty::Normal);
        sim.add_player(1, "Ece".into(), HazmatColor::SafetyOrange);
        let dt = 1.0 / 60.0;

        // Within coyote window (0.08s remaining): jump succeeds mid-air!
        sim.set_airborne_coyote_for_test(1, 0.5, -1.0, 0.08);
        sim.trigger_jump(1);
        sim.step(dt);
        let loc = sim.player_locomotion(1);
        assert!(loc.just_jumped, "jump should succeed inside coyote time");
        assert!(loc.vy > 6.5);

        // Outside coyote window (0.0s remaining): does NOT jump immediately, buffers until landing!
        sim.set_airborne_coyote_for_test(1, 0.14, -5.0, 0.0);
        sim.trigger_jump(1);
        sim.step(dt);
        let mid = sim.player_locomotion(1);
        assert!(!mid.just_jumped, "cannot mid-air jump after coyote grace expires");
        assert!(!mid.grounded);

        // Next steps hit ground -> buffered jump fires automatically right after landing!
        let mut saw_land = false;
        let mut saw_buffered_rejump = false;
        for _ in 0..10 {
            sim.step(dt);
            let l = sim.player_locomotion(1);
            if l.just_landed_impact > 0.0 {
                saw_land = true;
            }
            if saw_land && l.just_jumped {
                saw_buffered_rejump = true;
                assert!(!l.grounded && l.vy > 6.5);
                break;
            }
        }
        assert!(saw_land, "expected landing before buffered rejump");
        assert!(saw_buffered_rejump, "pre-landing buffered jump must fire on landing");
    }

    #[test]
    fn ceiling_clamp_prevents_head_clipping_in_low_ceiling_biomes() {
        // Level 2 Pipe Dreams has the lowest ceiling (2.95m -> max head 2.65m).
        let mut sim = sim::MatchSimulation::new(404, Some(BiomeId::Level2PipeDreams), GameMode::Endless, Difficulty::Normal);
        sim.add_player(1, "Bora".into(), HazmatColor::HazardYellow);
        let max_head = BiomeId::Level2PipeDreams.ceiling_height() - 0.30;
        let dt = 1.0 / 60.0;

        sim.trigger_jump(1);
        let mut hit_clamp = false;
        for _ in 0..80 {
            sim.step(dt);
            let p = sim.player_state(1).unwrap();
            let loc = sim.player_locomotion(1);
            assert!(
                p.y <= max_head + 1e-4,
                "player head clipped ceiling: y={} > max_head={max_head}",
                p.y
            );
            assert!(
                loc.foot_y + 1.66 <= max_head + 1e-3,
                "foot_y + eye exceeded ceiling clearance: {}",
                loc.foot_y + 1.66
            );
            if (p.y - max_head).abs() < 0.02 {
                hit_clamp = true;
            }
            if loc.grounded {
                break;
            }
        }
        assert!(hit_clamp, "expected Level 2 jump to reach and clamp cleanly under ceiling");
    }

    #[test]
    fn crouch_spring_easing_and_auto_stand_on_jump() {
        let mut sim = sim::MatchSimulation::new(505, Some(BiomeId::Poolrooms), GameMode::Endless, Difficulty::Normal);
        sim.add_player(1, "Sude".into(), HazmatColor::DeepTeal);
        let dt = 1.0 / 60.0;

        // Crouch down: crisp fast dip (~0.16s).
        sim.apply_input(1, PlayerInput { seq: 1, crouch: true, ..Default::default() });
        sim.step(dt);
        assert_eq!(sim.player_locomotion(1).posture_changed_to_crouch, Some(true));
        let mut prev_blend = sim.player_locomotion(1).crouch_blend;
        for _ in 0..9 {
            sim.step(dt);
            let l = sim.player_locomotion(1);
            assert!(l.posture_changed_to_crouch.is_none(), "posture edge flag must clear");
            assert!(l.crouch_blend >= prev_blend - 1e-4, "crouch down should be crisp without overshoot");
            prev_blend = l.crouch_blend;
        }
        // ~0.167s elapsed -> nearly fully crouched!
        assert!(
            sim.player_locomotion(1).crouch_blend > 0.88,
            "expected fast crouch dip (~0.16s), got {}",
            sim.player_locomotion(1).crouch_blend
        );
        for _ in 0..20 {
            sim.step(dt);
        }
        assert!((sim.player_locomotion(1).crouch_blend - 1.0).abs() < 0.01);
        assert!(sim.player_state(1).unwrap().crouching);
        assert!((sim.player_state(1).unwrap().y - 1.02).abs() < 0.015);

        // Jump while crouched -> auto-stands smoothly first!
        sim.trigger_jump(1);
        sim.step(dt);
        let jloc = sim.player_locomotion(1);
        assert!(jloc.just_jumped);
        assert_eq!(jloc.posture_changed_to_crouch, Some(false));
        assert!(!sim.player_state(1).unwrap().crouching);

        let mut min_blend = jloc.crouch_blend;
        for _ in 0..40 {
            sim.step(dt);
            let l = sim.player_locomotion(1);
            min_blend = min_blend.min(l.crouch_blend);
            assert!(l.crouch_blend.is_finite());
        }
        // Subtle damped buoyancy overshoot (<0.08) then settled cleanly at 0.0.
        assert!(min_blend >= -0.06, "overshoot must stay tightly damped, got {min_blend}");
        assert!(
            sim.player_locomotion(1).crouch_blend.abs() < 0.02,
            "expected stand-up to settle at 0.0, got {}",
            sim.player_locomotion(1).crouch_blend
        );
    }
}
