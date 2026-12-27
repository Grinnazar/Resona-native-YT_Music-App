//! The chapters of the night. Each one is a small play with its own actors; most of them change
//! something that stays that way until the song is over.

mod angels;
mod candles;
mod clock;
mod crypt;
mod dawn;
mod ferry;
mod flight;
mod gate;
mod horseman;
mod organ;
mod reaper;
mod roses;
mod waltz;

use super::figure::{Extra, Who};
use super::ossuary::Pal;
use super::raven::Mate;
use super::solid::{v3, Lamp, Painter};
use super::{World, BLUE};
use crate::tale::script::{Chapter, Mood, Part};
use crate::tale::Tick;

pub trait Act: Send {
    fn begin(&mut self, w: &mut World, t: &Tick);
    fn step(&mut self, w: &mut World, t: &Tick);
    /// May somebody drop in who does not belong to the story?
    fn welcome(&self) -> bool {
        true
    }
    /// The next chapter begins: whatever has not been finished yet is finished now.
    fn end(&mut self, _w: &mut World) {}
    fn lamps(&self, _w: &World, _out: &mut Vec<Lamp>) {}
    /// Things with a surface.
    fn draw(&self, _p: &mut Painter, _w: &World) {}
    fn shadows(&self, _p: &mut Painter, _w: &World) {}
    /// Water or a polished floor, when the place has one.
    fn surface(&self, _p: &mut Painter, _w: &World) {}
    /// Any other floor, for places without a graveyard's ground.
    fn ground(&self, _p: &mut Painter, _w: &World) {}
    /// Light and see-through things.
    fn shine(&self, _p: &mut Painter, _w: &World) {}
    /// In front of everything.
    fn over(&self, _p: &mut Painter, _w: &World) {}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Gate,
    Candles,
    Ferry,
    Waltz,
    Roses,
    Crypt,
    Flight,
    Horseman,
    Angels,
    Organ,
    Clock,
    Reaper,
    Dawn,
}

impl Kind {
    /// What may happen in this chapter.
    pub fn pool(ch: &Chapter) -> &'static [Kind] {
        match (ch.part, ch.mood) {
            (Part::Departure, _) => &[Kind::Gate],
            (Part::Arrival, _) => &[Kind::Dawn],
            (Part::Climax, _) => &[Kind::Reaper, Kind::Organ, Kind::Horseman, Kind::Clock],
            (_, Mood::Calm) => &[Kind::Candles, Kind::Ferry, Kind::Roses, Kind::Crypt],
            (_, Mood::Flow) => &[Kind::Waltz, Kind::Roses, Kind::Candles, Kind::Ferry, Kind::Crypt, Kind::Flight],
            (_, Mood::Wild) => &[Kind::Horseman, Kind::Angels, Kind::Waltz, Kind::Flight, Kind::Clock],
        }
    }

    pub fn make(self) -> Box<dyn Act> {
        match self {
            Kind::Gate => Box::<gate::Gate>::default(),
            Kind::Candles => Box::<candles::Candles>::default(),
            Kind::Ferry => Box::<ferry::Ferry>::default(),
            Kind::Waltz => Box::<waltz::Waltz>::default(),
            Kind::Roses => Box::<roses::Roses>::default(),
            Kind::Crypt => Box::<crypt::Crypt>::default(),
            Kind::Flight => Box::<flight::Flight>::default(),
            Kind::Horseman => Box::<horseman::Horseman>::default(),
            Kind::Angels => Box::<angels::Angels>::default(),
            Kind::Organ => Box::<organ::Organ>::default(),
            Kind::Clock => Box::<clock::Clock>::default(),
            Kind::Reaper => Box::<reaper::Reaper>::default(),
            Kind::Dawn => Box::<dawn::Dawn>::default(),
        }
    }

    /// Another window of the church shines after every chapter.
    pub fn keepsake_light(self, w: &mut World) {
        w.window(if w.windows < 1.0 { 1.0 } else { 2.0 });
        w.glow_up = 1.0;
    }

    /// What a chapter leaves behind when it was over before anyone looked.
    pub fn keepsake(self, w: &mut World) {
        self.keepsake_light(w);
        match self {
            Kind::Gate => {
                w.gate_open = 1.9;
                for g in &mut w.gate {
                    g.x = 1.9;
                }
                w.posts = 200.0;
                w.posts_now = 200.0;
                let at = w.girl.at;
                w.free(at, BLUE);
            }
            Kind::Candles => {
                for c in &mut w.yard().candles {
                    c.lit = c.at.z < 36.0;
                }
                w.wave = Some((v3(0.0, 0.0, 30.0), 120.0));
            }
            Kind::Ferry => {
                w.sky.lanterns = 1.0;
                w.meet(Who::Ferryman);
            }
            Kind::Waltz => {
                w.wear(Extra::Crown);
                w.meet(Who::Gent);
                w.meet(Who::Lady);
            }
            Kind::Roses => w.wear(Extra::Rose),
            Kind::Crypt => w.pal = Some(Pal::new(w.girl.at, 0.0)),
            Kind::Flight => w.perch = Some(Mate::new(w.girl.at)),
            Kind::Horseman => {
                w.pumpkin = true;
                w.meet(Who::Rider);
            }
            Kind::Angels => {
                w.wear(Extra::Wings);
                w.wake_angels();
                w.meet(Who::Angel);
            }
            Kind::Organ => {
                w.window(20.0);
                w.meet(Who::Ghost);
            }
            Kind::Clock => {
                w.clock = 1.0;
                w.hours = w.hours.max(0.0);
            }
            Kind::Reaper => {
                let at = w.yard().path.at(50.0) + v3(2.2, 0.0, 0.0);
                w.plant_scythe(at, 2.4);
            }
            Kind::Dawn => {}
        }
    }
}
