//! 06 · Jazz: a glowing coil in a glass tube and real smoke. The heat wanders through the wire, warms
//! the smoke above it and lets it rise; the user's hand can stir it.

use std::f32::consts::TAU;

use crate::progress_bar::scene::rng::{lerp, noise3, scale_rgb, smoothstep, Rng, Wander};
use crate::progress_bar::scene::smoke::{Nature, Smoke};
use crate::progress_bar::scene::sprites::{Shape, Sprite};
use crate::progress_bar::scene::{Moment, Picture, Scene, Stage, ROW_LEN};

const TUBE: f32 = 8.0;
const NATURE: Nature = Nature { buoyancy: 300.0, fade: 3.0, cool: 1.3, swirl: 9.0, floor: TUBE, coarse: 1.0 };

/// Place the smoke comes from. It strolls along the tube.
struct Vent {
    x: f32,
    stroll: Wander,
    flow: Wander,
    home: f32,
}

struct Mote {
    x: f32,
    y: f32,
    size: f32,
    look: f32,
}

/// Air pushed up by a beat; the smoke rolls up around it.
struct Puff {
    x: f32,
    age: f32,
    power: f32,
}

pub struct Jazz {
    smoke: Smoke,
    heat: Vec<f32>,
    /// Angle of the winding at every point of the coil; its pitch is a little uneven.
    winding: Vec<f32>,
    vents: Vec<Vent>,
    puffs: Vec<Puff>,
    motes: Vec<Mote>,
    breeze: Wander,
    rng: Rng,
}

impl Jazz {
    pub fn new(stage: Stage, head: f32, seed: f32) -> Self {
        let mut rng = Rng::new(seed, 65);
        let mut angle = 0.0;
        let step = stage.w / ROW_LEN as f32;
        let winding = (0..ROW_LEN).map(|i| {
            let x = i as f32 * step;
            // Hand-wound: the turns sit tighter in some places.
            let pitch = 5.4 + 1.5 * noise3(x * 0.021, seed * 70.0, 0.0) + 0.6 * noise3(x * 0.09, seed * 70.0, 4.0);
            angle += TAU / pitch * step;
            angle
        }).collect();
        let vents = (0..(stage.w / 62.0).ceil().max(2.0) as usize).map(|i| {
            let home = (i as f32 + 0.2 + 0.6 * rng.unit()) * 62.0;
            Vent { x: home, stroll: Wander::default(), flow: Wander::default(), home }
        }).collect();
        let motes = (0..(stage.w / 13.0) as usize).map(|_| Mote { x: rng.unit() * stage.w, y: rng.range(TUBE + 2.0, stage.up - 4.0), size: rng.range(0.3, 0.75), look: rng.unit() }).collect();
        Self {
            smoke: Smoke::new(stage, NATURE),
            heat: (0..ROW_LEN).map(|i| if i as f32 * step < head { 0.45 } else { 0.0 }).collect(),
            winding,
            vents,
            puffs: Vec::new(),
            motes,
            breeze: Wander::default(),
            rng,
        }
    }

    /// Current heats the wire unevenly, the heat spreads along it and is radiated away.
    fn glow(&mut self, m: &Moment) {
        let a = m.audio;
        let step = m.stage.w / ROW_LEN as f32;
        let spread = (46.0 / (step * step) * m.dt).min(0.24);
        let power = 0.24 + 0.62 * a.loud * (0.35 + 0.65 * a.bass) + 0.22 * a.rms;
        let mut left = self.heat[0];
        for i in 0..ROW_LEN {
            let x = (i as f32 + 0.5) * step;
            let here = self.heat[i];
            let right = self.heat[(i + 1).min(ROW_LEN - 1)];
            let on = smoothstep(m.head + 1.0, m.head - 3.0, x);
            // Hot spots wander; the music sits in different places of the wire.
            let spot = 0.70 + 0.55 * noise3(x * 0.026, m.time * 0.36, 0.0) + 0.45 * a.band(0.5 + 0.5 * noise3(x * 0.011, m.time * 0.10, 7.0));
            let beat = a.pulse * 0.30 * (0.4 + a.bass);
            let gain = on * (power * spot + beat) * 3.6;
            let next = here + (left + right - 2.0 * here) * spread + (gain - 3.4 * here * (0.35 + here)) * m.dt;
            left = here;
            self.heat[i] = next.clamp(0.0, 1.35);
        }
    }

    fn heat_at(&self, x: f32, w: f32) -> f32 {
        let f = (x / w * ROW_LEN as f32 - 0.5).clamp(0.0, ROW_LEN as f32 - 1.001);
        lerp(self.heat[f as usize], self.heat[f as usize + 1], f.fract())
    }

    fn steam(&mut self, m: &Moment) {
        let a = m.audio;
        for v in &mut self.vents {
            let stroll = v.stroll.step(&mut self.rng, m.dt, 6.0);
            let flow = v.flow.step(&mut self.rng, m.dt, 1.7);
            v.x = v.home + stroll * 42.0;
            if v.x < 0.0 || v.x > m.head {
                continue;
            }
            let rate = (3.0 + 6.0 * a.loud * (0.4 + 0.6 * a.mid)) * smoothstep(-0.7, 0.6, flow);
            self.smoke.emit(v.x, TUBE + 2.0, 3.8, rate, 0.9, m.dt);
        }
        // The playhead smokes like a cigarette in an ashtray.
        self.smoke.emit(m.head, 12.0, 2.8, 7.0 + 4.0 * a.loud, 1.0, m.dt);

        let density = (m.head / 350.0).clamp(0.3, 4.4);
        if a.kick || a.beat || a.drop > 0.0 {
            let n = (density * if a.drop > 0.0 { 3.0 } else { 1.2 }).ceil() as usize;
            for _ in 0..n {
                let power = if a.drop > 0.0 { 1.0 + 0.6 * a.drop } else { 0.35 + 0.6 * a.bass * a.loud };
                self.puffs.push(Puff { x: self.rng.unit() * m.head, age: 0.0, power });
            }
        }
        if let Some(x) = m.click {
            self.puffs.push(Puff { x, age: 0.0, power: 1.2 });
        }
        for p in &mut self.puffs {
            p.age += m.dt;
            self.smoke.emit(p.x, TUBE + 3.0, 5.0, 9.0 * p.power, 1.0, m.dt);
            self.smoke.blow(p.x, TUBE + 5.0, 11.0, 0.0, 620.0 * p.power * m.dt);
        }
        self.puffs.retain(|p| p.age < 0.14);

        let breeze = self.breeze.step(&mut self.rng, m.dt, 5.0) * 9.0;
        self.smoke.step(m.dt, breeze, 60.0 + 50.0 * a.mid, m.pointer);
    }
}

impl Scene for Jazz {
    fn step(&mut self, m: &Moment) {
        self.glow(m);
        self.steam(m);
        let (w, up) = (m.stage.w, m.stage.up);
        for d in &mut self.motes {
            let (u, v) = self.smoke.wind(d.x, d.y);
            d.x += (u * 0.8 + 2.0 * noise3(d.look * 90.0, m.time * 0.2, 0.0)) * m.dt;
            d.y += (v * 0.8 - 1.5 + 2.0 * noise3(d.look * 90.0, m.time * 0.2, 9.0)) * m.dt;
            if d.x < -10.0 || d.x > w + 10.0 || d.y > up || d.y < TUBE + 1.0 {
                (d.x, d.y) = (self.rng.unit() * w, self.rng.range(TUBE + 2.0, up - 6.0));
                d.look = self.rng.unit();
            }
        }
    }

    fn draw(&mut self, m: &Moment, pic: &mut Picture) {
        self.smoke.paint(&mut pic.field);
        for (i, cell) in pic.row_mut(0).iter_mut().enumerate() {
            let x = (i as f32 + 0.5) / ROW_LEN as f32 * m.stage.w;
            // The hot wire gets longer and sags.
            let sag = -1.1 * self.heat[i] * (0.6 + 0.4 * noise3(x * 0.03, m.time * 0.5, 3.0));
            *cell = [self.heat[i], self.winding[i], sag, 0.0];
        }
        // Light of the coil, spread out far enough to colour the smoke.
        let mut wide = self.heat.clone();
        for pass in [1usize, 2, 4, 8] {
            let src = wide.clone();
            for i in 0..ROW_LEN {
                let (a, b) = (i.saturating_sub(pass), (i + pass).min(ROW_LEN - 1));
                wide[i] = (src[a] + 2.0 * src[i] + src[b]) * 0.25;
            }
        }
        for (cell, w) in pic.row_mut(0).iter_mut().zip(&wide) {
            cell[3] = *w;
        }
        pic.knobs[0] = [TUBE, 0.0, 0.0, 0.0];
        for d in &self.motes {
            let lit = self.heat_at(d.x, m.stage.w) * smoothstep(m.stage.up, TUBE, d.y);
            let twinkle = 0.55 + 0.45 * noise3(d.look * 50.0, m.time * 0.9, 5.0);
            pic.front.push(Sprite::glow(d.x, d.y, d.size * 3.6, scale_rgb([1.0, 0.70, 0.36], (0.10 + 0.95 * lit) * twinkle)));
        }
        // Brass sockets at both ends of the tube.
        for (x, side) in [(-6.5f32, -1.0f32), (m.stage.w + 6.5, 1.0)] {
            pic.front.push(Sprite::along(Shape::Block, [x - 3.6, 0.0], [x + 3.6, 0.0], TUBE - 0.6, [0.58, 0.41, 0.20], 1.0).with(0.22, 0.9));
            pic.front.push(Sprite::along(Shape::Block, [x + side * 3.4, 0.0], [x + side * 5.2, 0.0], 3.4, [0.42, 0.30, 0.16], 1.0).with(0.3, 0.6));
        }
        let heat = self.heat_at(m.head - 4.0, m.stage.w);
        pic.front.push(Sprite::glow(m.head, 11.0, 9.0, scale_rgb([1.0, 0.42, 0.12], 0.35 + 0.5 * heat)));
    }
}
