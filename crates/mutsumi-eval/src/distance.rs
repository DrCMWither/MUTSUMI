pub fn js_divergence(p: &[f64], q: &[f64]) -> f64 {
    let n = p.len().min(q.len());
    if n == 0 {
        return 1.0;
    }

    let mut m = vec![0.0; n];

    for i in 0..n {
        m[i] = 0.5 * (p[i] + q[i]);
    }

    let js = 0.5 * kl_divergence(&p[..n], &m) + 0.5 * kl_divergence(&q[..n], &m);

    // With log2, Jensen-Shannon divergence is in [0, 1].
    js.clamp(0.0, 1.0)
}

fn kl_divergence(p: &[f64], q: &[f64]) -> f64 {
    let mut acc = 0.0;

    for (&pi, &qi) in p.iter().zip(q.iter()) {
        if pi > 0.0 && qi > 0.0 {
            acc += pi * (pi / qi).log2();
        }
    }

    acc
}

pub fn ks_distance(mut a: Vec<f64>, mut b: Vec<f64>) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 1.0;
    }

    a.sort_by(|x, y| x.total_cmp(y));
    b.sort_by(|x, y| x.total_cmp(y));

    let mut i = 0;
    let mut j = 0;
    let mut max_diff: f64 = 0.0;

    while i < a.len() && j < b.len() {
        let x = a[i].min(b[j]);

        while i < a.len() && a[i] <= x {
            i += 1;
        }

        while j < b.len() && b[j] <= x {
            j += 1;
        }

        let fa = i as f64 / a.len() as f64;
        let fb = j as f64 / b.len() as f64;

        max_diff = max_diff.max((fa - fb).abs());
    }

    max_diff.clamp(0.0, 1.0)
}

pub fn abs_diff_unit(a: f64, b: f64) -> f64 {
    (a - b).abs().clamp(0.0, 1.0)
}