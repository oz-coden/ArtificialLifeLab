use artificial_life_lab::{Config, World, MODEL_VERSION};
use std::io::{self, Write};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len()!=6 {
        return Err("usage: artificial-life-lab SEED TICKS SIDE INITIAL CAPACITY REGEN".into());
    }
    let seed=args[0].parse::<u64>()?;
    let ticks=args[1].parse::<u64>()?;
    let cfg=Config{side:args[2].parse()?,initial:args[3].parse()?,capacity:args[4].parse()?,regen:args[5].parse()?};
    let mut w=World::new(cfg.clone(),seed)?;
    let mut out=io::BufWriter::new(io::stdout().lock());
    writeln!(out,"model_version,seed,side,initial,capacity,regen,tick,population,resource,energy,births,deaths")?;
    for tick in 0..=ticks {
        if tick%100==0 || tick==ticks {
            let s=w.stats();
            writeln!(out,"{},{},{},{},{},{},{},{},{},{},{},{}",MODEL_VERSION,seed,cfg.side,cfg.initial,cfg.capacity,cfg.regen,s.tick,s.population,s.resource,s.energy,s.births,s.deaths)?;
        }
        if tick<ticks { w.step(); }
    }
    out.flush()?;
    Ok(())
}
