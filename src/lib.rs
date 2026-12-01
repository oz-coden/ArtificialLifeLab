pub const MODEL_VERSION: &str = "baseline-1";
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub side: usize,
    pub initial: usize,
    pub capacity: usize,
    pub regen: u16,
}
impl Default for Config {
    fn default() -> Self { Self { side: 64, initial: 100, capacity: 2000, regen: 1 } }
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Agent { x: usize, y: usize, energy: u16, weights: [u8;5] }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stats { pub tick: u64, pub population: usize, pub resource: u64, pub energy: u64, pub births: u64, pub deaths: u64 }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct World {
    cfg: Config, rng: u64, cells: Vec<u16>, agents: Vec<Agent>,
    tick: u64, births: u64, deaths: u64,
}
impl World {
    pub fn new(cfg: Config, seed: u64) -> Result<Self, &'static str> {
        if !(1..=4096).contains(&cfg.side) || cfg.initial > cfg.capacity || cfg.capacity > 1_000_000 || cfg.regen > 16 {
            return Err("invalid configuration");
        }
        let mut w = Self { cells: vec![16;cfg.side*cfg.side], cfg, rng: seed, agents: Vec::new(), tick: 0, births: 0, deaths: 0 };
        for _ in 0..w.cfg.initial {
            let x = w.draw(w.cfg.side as u64) as usize;
            let y = w.draw(w.cfg.side as u64) as usize;
            let mut weights = [1;5];
            for weight in &mut weights { *weight = (w.draw(16)+1) as u8; }
            w.agents.push(Agent {x,y,energy:16,weights});
        }
        Ok(w)
    }
    fn draw(&mut self, n: u64) -> u64 {
        self.rng = self.rng.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.rng;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        (z ^ (z >> 31)) % n
    }
    pub fn step(&mut self) {
        for cell in &mut self.cells { *cell = cell.saturating_add(self.cfg.regen).min(16); }
        let old = std::mem::take(&mut self.agents);
        let mut alive = Vec::with_capacity(old.len());
        let mut children = Vec::new();
        let mut occupied = old.len();
        let side = self.cfg.side;
        for mut a in old {
            a.energy = a.energy.saturating_sub(1);
            if a.energy == 0 { self.deaths += 1; occupied -= 1; continue; }
            let sum: u64 = a.weights.iter().map(|&v| v as u64).sum();
            let mut draw = self.draw(sum);
            let mut action = 0;
            for (i, &weight) in a.weights.iter().enumerate() {
                if draw < weight as u64 { action = i; break; }
                draw -= weight as u64;
            }
            match action {
                1 => a.y = (a.y + side - 1) % side,
                2 => a.x = (a.x + 1) % side,
                3 => a.y = (a.y + 1) % side,
                4 => a.x = (a.x + side - 1) % side,
                _ => {}
            }
            let cell = &mut self.cells[a.y*side+a.x];
            let food = (*cell).min(4).min(32-a.energy);
            *cell -= food;
            a.energy += food;
            if a.energy >= 24 && occupied < self.cfg.capacity {
                a.energy -= 12;
                let mut child = a.clone();
                child.energy = 12;
                for weight in &mut child.weights {
                    if self.draw(16) == 0 {
                        *weight = if self.draw(2) == 0 { weight.saturating_sub(1).max(1) } else { weight.saturating_add(1) };
                    }
                }
                children.push(child);
                occupied += 1;
                self.births += 1;
            }
            alive.push(a);
        }
        alive.extend(children);
        self.agents = alive;
        self.tick += 1;
    }
    pub fn stats(&self) -> Stats {
        Stats { tick:self.tick, population:self.agents.len(), resource:self.cells.iter().map(|&v| v as u64).sum(), energy:self.agents.iter().map(|a| a.energy as u64).sum(), births:self.births, deaths:self.deaths }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reproducible() {
        let mut a=World::new(Config::default(),42).unwrap();
        let mut b=a.clone();
        for _ in 0..500 { a.step(); b.step(); assert_eq!(a,b); }
    }
    #[test]
    fn invariants() {
        let cfg=Config{side:8,initial:20,capacity:50,regen:1};
        let mut w=World::new(cfg.clone(),7).unwrap();
        for _ in 0..500 {
            w.step();
            let s=w.stats();
            assert!(s.population<=cfg.capacity);
            assert_eq!(s.population as u64+s.deaths,cfg.initial as u64+s.births);
            assert!(w.cells.iter().all(|&v|v<=16));
            assert!(w.agents.iter().all(|a|a.x<cfg.side && a.y<cfg.side && a.energy>0 && a.energy<=32 && a.weights.iter().all(|&v|v>0)));
        }
    }
    #[test]
    fn extinction() {
        let mut w=World::new(Config{side:1,initial:1,capacity:1,regen:0},1).unwrap();
        for _ in 0..100 { w.step(); }
        assert_eq!(w.stats().population,0);
        assert_eq!(w.stats().deaths,1);
    }
    #[test]
    fn invalid_config() {
        assert!(World::new(Config{side:0,..Config::default()},1).is_err());
    }
}
