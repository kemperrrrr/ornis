//! Temporary timing probe (#378 review M2). Not for merge.
#![allow(clippy::all, missing_docs)]
use std::time::Instant;

fn sphere(sectors: u32, stacks: u32) -> (Vec<[f32; 3]>, Vec<u32>) {
    let mut p = Vec::new();
    for i in 0..=stacks {
        let phi = std::f32::consts::PI * i as f32 / stacks as f32;
        for j in 0..=sectors {
            let th = 2.0 * std::f32::consts::PI * j as f32 / sectors as f32;
            p.push([phi.sin() * th.cos(), phi.cos(), phi.sin() * th.sin()]);
        }
    }
    let mut ix = Vec::new();
    for i in 0..stacks {
        for j in 0..sectors {
            let a = i * (sectors + 1) + j;
            let b = a + sectors + 1;
            if i != 0 { ix.extend([a, b, a + 1]); }
            if i != stacks - 1 { ix.extend([a + 1, b, b + 1]); }
        }
    }
    (p, ix)
}

fn chained(p: &[[f32; 3]], ix: &[u32]) -> Vec<usize> {
    let mut input = ix.to_vec();
    let mut dst = vec![0u32; ix.len()];
    let mut target = ix.len();
    let mut out = vec![ix.len() / 3];
    for e in [0.02f32, 0.05, 0.12] {
        target = (target as f32 * 0.25) as usize / 3 * 3;
        if target < 24 { break; }
        let n = meshopt_rs::simplify::simplify(&mut dst, &input, p, target.min(input.len()), e);
        if n == 0 || n as f32 > input.len() as f32 * 0.8 { continue; }
        input = dst[..n].to_vec();
        out.push(n / 3);
    }
    out
}

#[test]
fn timing() {
    for (s, t) in [(64, 32), (256, 128), (512, 256), (1024, 512)] {
        let (p, ix) = sphere(s, t);
        let tris = ix.len() / 3;
        let t0 = Instant::now();
        let chain = ornis_assets::mesh_lod::generate_lod_chain(&p, &ix);
        let a = t0.elapsed();
        let t1 = Instant::now();
        let c = chained(&p, &ix);
        let b = t1.elapsed();
        let levels: Vec<usize> = chain.levels.iter().map(|r| r.len() / 3).collect();
        println!("TIMING tris={tris} from_source={:.2}ms levels={levels:?} chained={:.2}ms levels={c:?}", a.as_secs_f64() * 1e3, b.as_secs_f64() * 1e3);
    }
}
