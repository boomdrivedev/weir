//! weir's own pack passes its own check, held to "weir's pack passes its
//! own check" (conformance-pack;
//! every-pack-case-is-one-folder-under-its-shape-and-cites-what-it-exercises),
//! its cases of each of the eight shapes read, `tick` and `delivery` among
//! them.

use std::collections::BTreeSet;

use crate::{check, satisfies, Clause, Fault, Pack, Shape};

#[test]
fn the_repositorys_pack() {
    let pack = Pack::embedded();
    let checked = check(&pack).unwrap_or_else(|faults| {
        panic!(
            "{}",
            faults
                .iter()
                .map(Fault::to_string)
                .collect::<Vec<_>>()
                .join("\n")
        )
    });
    for shape in Shape::ALL {
        assert!(checked.read[&shape] > 0, "no case of {shape} read");
    }
    assert!(checked.read[&Shape::Tick] > 0, "no tick case read");
    assert!(checked.to_string().contains(" tick"), "{checked}");
    assert!(checked.to_string().contains(" delivery"), "{checked}");
    println!("{checked}");
}

#[test]
fn the_branch_cases_cite_every_counted_clause_on_the_shared_branch() {
    let pack = Pack::embedded();
    let cited: BTreeSet<Clause> = pack
        .cases(Shape::Branch)
        .iter()
        .flat_map(|case| satisfies(case).unwrap_or_else(|why| panic!("{why}")))
        .collect();
    for clause in 44..=50 {
        assert!(
            cited.contains(&Clause::number(clause)),
            "no branch case cites {clause}"
        );
    }
}

#[test]
fn the_delivery_cases_cite_every_counted_clause_on_deliveries() {
    let pack = Pack::embedded();
    let cited: BTreeSet<Clause> = pack
        .cases(Shape::Delivery)
        .iter()
        .flat_map(|case| satisfies(case).unwrap_or_else(|why| panic!("{why}")))
        .collect();
    for clause in 100..=107 {
        assert!(
            cited.contains(&Clause::number(clause)),
            "no delivery case cites {clause}"
        );
    }
}

#[test]
fn the_tick_cases_cite_every_clause_on_the_engine_and_the_tick() {
    let pack = Pack::embedded();
    let cited: BTreeSet<Clause> = pack
        .cases(Shape::Tick)
        .iter()
        .flat_map(|case| satisfies(case).unwrap_or_else(|why| panic!("{why}")))
        .collect();
    for clause in 96..=99 {
        assert!(
            cited.contains(&Clause::number(clause)),
            "no tick case cites {clause}"
        );
    }
}
