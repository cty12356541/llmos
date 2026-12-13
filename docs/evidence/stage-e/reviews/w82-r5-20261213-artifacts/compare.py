"""Compare two pinned Rust predicates on the *same* archived job measurements.

Run from a clone containing both commits. No network or benchmark invocation.
"""
from hashlib import sha256
from pathlib import Path
import subprocess
import tempfile

SOURCE = "crates/nlos-task/tests/c_bench_task_sharded_scale.rs"
BASE = ("ed4a12657b54b16db5bd7e53e35117e6c4556d02",
        "b1692bcbf47205f595d2ffbd9d488d31e6c875dcc5cf9a244e9afa6fc64d0dee")
CANDIDATE = ("39006414537c0080a7262f68aee1404928832e43",
             "9db3632212ed42363f26f4a7c480ec5735a255e52c5f7718895a3a4649dfb096")

# Job/attempt, parallelism, expected base and candidate verdicts, then
# (shards, ops/s, commit p50/p95/p99 us, control p50/p95/p99 us).
# Job 141653680484 emitted the base verdict. Others emitted the candidate one.
CASES = [
    ("141653680484/1", 4, False, True, [
        (1, 112.4, 8948, 36104, 45872, 282, 4271, 4271),
        (2, 44.7, 33365, 105411, 159435, 326, 30500, 30570),
        (4, 53.5, 75080, 205077, 222375, 317, 32778, 44208),
        (8, 50.1, 156454, 376342, 432232, 347, 94081, 98001),
    ]),
    ("141653680484/2", 4, False, True, [
        (1, 117.3, 8110, 33684, 39666, 271, 4624, 4624),
        (2, 50.3, 35580, 82800, 130571, 321, 23969, 24359),
        (4, 49.9, 78676, 190231, 244625, 395, 48343, 63771),
        (8, 50.5, 158135, 374074, 475461, 358, 81837, 94445),
    ]),
    ("141653680484/3", 4, False, True, [
        (1, 119.7, 8271, 35827, 39251, 262, 15149, 15149),
        (2, 46.9, 36060, 96165, 143600, 303, 30420, 41313),
        (4, 53.7, 78040, 188387, 200730, 358, 44203, 48229),
        (8, 49.1, 156350, 441956, 446636, 384, 91617, 95796),
    ]),
    ("141659286459/1", 4, False, False, [
        (1, 550.5, 2306, 3197, 4347, 227, 613, 613),
        (2, 957.2, 2701, 3445, 5862, 339, 619, 1245),
        (4, 918.5, 3551, 11852, 68990, 360, 1762, 3052),
        (8, 1372.7, 5500, 21838, 41289, 461, 2388, 3505),
    ]),
    ("141659286459/2", 4, True, True, [
        (1, 455.9, 2281, 3016, 4254, 232, 484, 484),
        (2, 806.4, 2427, 4135, 6853, 300, 791, 2194),
        (4, 1387.1, 3409, 6504, 9833, 342, 1243, 5846),
        (8, 1505.5, 5691, 12187, 17505, 381, 3771, 6951),
    ]),
    ("141659286542/1", 5, True, True, [
        (1, 905.9, 1496, 2618, 3273, 164, 454, 454),
        (2, 1617.2, 1684, 3235, 5025, 204, 466, 529),
        (4, 2350.7, 1962, 3455, 14600, 273, 660, 892),
        (8, 2702.5, 3081, 6586, 28596, 369, 1294, 1581),
    ]),
    ("141659286612/1", 4, True, True, [
        (1, 101.8, 9408, 32622, 46800, 337, 7078, 7078),
        (2, 44.3, 45819, 123355, 246601, 384, 37228, 43368),
        (4, 59.8, 64026, 170024, 254112, 346, 46229, 48045),
        (8, 86.0, 89966, 321451, 489618, 387, 71439, 95824),
    ]),
]


def source(pin):
    commit, digest = pin
    body = subprocess.check_output(["git", "show", f"{commit}:{SOURCE}"])
    if sha256(body).hexdigest() != digest:
        raise ValueError(f"unexpected predicate source in {commit}")
    return body.decode()


def function(body, name):
    start = body.index(f"fn {name}(")
    return body[start:body.index("\n}", start) + 2]


def latency(p50, p95, p99):
    return f"Lat {{p50_us:{p50}, p95_us:{p95}, p99_us:{p99}}}"


def main():
    base, candidate = source(BASE), source(CANDIDATE)
    budget = function(base, "control_budget_satisfied")
    if budget != function(candidate, "control_budget_satisfied"):
        raise ValueError("control budgets differ")
    scale = "scaling_regime_satisfied"
    code = [
        """#[derive(Clone, Copy, Debug)]
struct Lat { p50_us: u64, p95_us: u64, p99_us: u64 }
struct ClusterRunSummary {
    shard_count: usize, aggregate_ops_per_sec: f64,
    commit_lat: Lat, control_lat: Lat,
}""",
        budget,
        function(base, scale).replace(scale, "base"),
        function(candidate, scale).replace(scale, "candidate"),
        "fn main() {",
    ]
    for job, cores, expected_base, expected_candidate, rows in CASES:
        if [r[0] for r in rows] != [1, 2, 4, 8]:
            raise ValueError(f"missing measurements in {job}")
        code.append("let sweep = [")
        for count, ops, *timings in rows:
            code.append(
                f"ClusterRunSummary {{shard_count:{count}, aggregate_ops_per_sec:{ops}, "
                f"commit_lat:{latency(*timings[:3])}, control_lat:{latency(*timings[3:])}}},"
            )
        code.extend([
            "];",
            f"let a = base(&sweep, {cores}).is_ok();",
            f"let b = candidate(&sweep, {cores}).is_ok();",
            f'println!("{job} old={{a}} new={{b}}");',
            f"assert_eq!((a,b), ({str(expected_base).lower()},{str(expected_candidate).lower()}));",
        ])
    code.append("}")
    with tempfile.TemporaryDirectory() as scratch:
        directory = Path(scratch)
        (directory / "check.rs").write_text("\n".join(code), encoding="utf-8")
        subprocess.run(["rustc", "--edition=2024", "check.rs"], cwd=directory, check=True)
        subprocess.run([str(directory / "check")], cwd=directory, check=True)


if __name__ == "__main__":
    main()
