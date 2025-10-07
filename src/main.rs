use std::{collections::HashSet, time::Instant};
use sparse_set::SparseSet;

fn main() {
    println!("Stride of 1000, 10_000 elements:");
    let indexes = (0..10_000).map(|i| i * 1000);
    bench_all(indexes.clone());

    println!("Mixed strides(1, 3, 5, 1000)");
    let indexes = (0..100).map(|i| i * 1000)
        .chain(
            (100_000..101_000).map(|i| i * 3)
        )
        .chain(
            (500_000..510_000).map(|i| i * 5)
        )
        .chain(
            (1_000_000..1_010_000).map(|i| i)
        );
    bench_all(indexes);

}

fn bench_all(
    indexes: impl Iterator<Item=usize> + Clone,
) {
    bench(
        indexes.clone(),
        || Vec::new(),
        |vec, i, v| {
            if i >= vec.len() {
                vec.resize(i + 1, None);
            }
            vec[i] = Some(v);
        },
        |vec, i| vec[i].as_ref(),
        |vec| vec.iter().flatten().sum(),
        |vec, i| vec[i].take(),
        "Vec Dynamic"
    );
    bench(
        indexes.clone(),
        || std::collections::HashMap::new(),
        |map, i, v| { map.insert(i, v); },
        |map, i| map.get(&i),
        |map| map.values().sum(),
        |map, i| map.remove(&i),
        "HashMap"
    );
    bench(
        indexes.clone(),
        || SparseSet::<usize, 32>::new(),
        |sparse_set, i, v| {sparse_set.insert(i, v);},
        |sparse_set, i| sparse_set.get(i),
        |sparse_set| sparse_set.values().sum(),
        |sparse_set, i| sparse_set.remove(i),
        "SparseSet - 32"
    );
    bench(
        indexes.clone(),
        || SparseSet::<usize, 64>::new(),
        |sparse_set, i, v| {sparse_set.insert(i, v);},
        |sparse_set, i| sparse_set.get(i),
        |sparse_set| sparse_set.values().sum(),
        |sparse_set, i| sparse_set.remove(i),
        "SparseSet - 64"
    );
    bench(
        indexes.clone(),
        || SparseSet::<usize, 256>::new(),
        |sparse_set, i, v| {sparse_set.insert(i, v);},
        |sparse_set, i| sparse_set.get(i),
        |sparse_set| sparse_set.values().sum(),
        |sparse_set, i| sparse_set.remove(i),
        "SparseSet - 256"
    );
    bench(
        indexes.clone(),
        || SparseSet::<usize>::new(),
        |sparse_set, i, v| {sparse_set.insert(i, v);},
        |sparse_set, i| sparse_set.get(i),
        |sparse_set| sparse_set.values().sum(),
        |sparse_set, i| sparse_set.remove(i),
        "SparseSet - 1024"
    );
    bench(
        indexes.clone(),
        || SparseSet::<usize, 4096>::new(),
        |sparse_set, i, v| {sparse_set.insert(i, v);},
        |sparse_set, i| sparse_set.get(i),
        |sparse_set| sparse_set.values().sum(),
        |sparse_set, i| sparse_set.remove(i),
        "SparseSet - 4096"
    );
    bench(
        indexes.clone(),
        || SparseSet::<usize, 16384>::new(),
        |sparse_set, i, v| {sparse_set.insert(i, v);},
        |sparse_set, i| sparse_set.get(i),
        |sparse_set| sparse_set.values().sum(),
        |sparse_set, i| sparse_set.remove(i),
        "SparseSet - 16384"
    );
}

fn bench<T>(
    indexes: impl Iterator<Item=usize> + Clone,
    f_init: impl Fn() -> T,
    f_insert: impl Fn(&mut T, usize, usize) -> (),
    f_get: impl Fn(&T, usize) -> Option<&usize>,
    f_sum: impl Fn(&T) -> usize,
    f_remove: impl Fn(&mut T, usize) -> Option<usize>,
    name: &str,
) {
    let mut init_duration = std::time::Duration::ZERO;
    let mut insert_duration = std::time::Duration::ZERO;
    let mut get_duration = std::time::Duration::ZERO;
    let mut sum_duration = std::time::Duration::ZERO;
    let mut remove_duration = std::time::Duration::ZERO;

    let iterations = 25;
    for _ in 0..iterations {
        let init_start = Instant::now();
        let mut container = f_init();
        let init_end = Instant::now();
        init_duration += init_end - init_start;

        let insert_start = Instant::now();
        for i in indexes.clone() {
            f_insert(&mut container, i, i);
        }
        let insert_end = Instant::now();
        insert_duration += insert_end - insert_start;
        let get_start = Instant::now();
        for i in indexes.clone() {
            assert_eq!(f_get(&container, i), Some(&i));
        }
        let get_end = Instant::now();
        get_duration += get_end - get_start;
        let sum_start = Instant::now();
        let sum: usize = f_sum(&container);
        let sum_end = Instant::now();
        assert_eq!(sum, indexes.clone().collect::<HashSet<usize>>().iter().sum());
        sum_duration += sum_end - sum_start;
        let remove_start = Instant::now();
        for i in indexes.clone() {
            assert_eq!(f_remove(&mut container, i), Some(i));
        }
        let remove_end = Instant::now();
        remove_duration += remove_end - remove_start;
    }
    println!("{:20}: Init time: {:12?}; Insert time: {:12?}; Get time: {:12?}; Iter time: {:12?}; Remove time: {:10?}",
        name,
        init_duration / iterations,
        insert_duration / iterations,
        get_duration / iterations / indexes.clone().count() as u32,
        sum_duration / iterations,
        remove_duration / iterations / indexes.clone().count() as u32
    );
}
