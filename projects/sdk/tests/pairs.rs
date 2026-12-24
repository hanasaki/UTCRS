// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
use hanaden_utcrs::{coverage, model::*, regression};
fn obs(n: usize) -> Vec<Observation> {
    (0..6)
        .map(|i| {
            Observation::new(
                &i.to_string(),
                if n & (1 << i) > 0 {
                    Status::Pass
                } else {
                    Status::Fail
                },
            )
        })
        .collect()
}
fn delta(a: usize, b: usize) {
    let d = regression::compare(&obs(a), &obs(b));
    assert_eq!(d.regressed.len(), (a & !b).count_ones() as usize);
    assert_eq!(d.fixed.len(), (b & !a).count_ones() as usize);
    assert_eq!(d.changed.len(), (a ^ b).count_ones() as usize)
}
fn sample(n: usize) -> coverage::Coverage {
    let mut s = String::from("SF:src.rs\n");
    for i in 0..6 {
        let x = (n >> i) & 1;
        s += &format!("DA:{},{x}\nBRDA:{},0,1,{x}\n", i + 1, i + 1)
    }
    coverage::parse(&s).unwrap()
}
fn union(a: usize, b: usize) {
    let mut c = sample(a);
    c.add(sample(b));
    for m in [c.lines, c.branches] {
        assert_eq!(m.len(), 6);
        assert_eq!(
            m.values().filter(|&&x| x).count(),
            (a | b).count_ones() as usize
        )
    }
}
#[test]
fn delta_00_00() {
    delta(0, 0)
}
#[test]
fn union_00_00() {
    union(0, 0)
}
#[test]
fn delta_00_01() {
    delta(0, 1)
}
#[test]
fn union_00_01() {
    union(0, 1)
}
#[test]
fn delta_00_02() {
    delta(0, 2)
}
#[test]
fn union_00_02() {
    union(0, 2)
}
#[test]
fn delta_00_03() {
    delta(0, 3)
}
#[test]
fn union_00_03() {
    union(0, 3)
}
#[test]
fn delta_00_04() {
    delta(0, 4)
}
#[test]
fn union_00_04() {
    union(0, 4)
}
#[test]
fn delta_00_05() {
    delta(0, 5)
}
#[test]
fn union_00_05() {
    union(0, 5)
}
#[test]
fn delta_00_06() {
    delta(0, 6)
}
#[test]
fn union_00_06() {
    union(0, 6)
}
#[test]
fn delta_00_07() {
    delta(0, 7)
}
#[test]
fn union_00_07() {
    union(0, 7)
}
#[test]
fn delta_00_08() {
    delta(0, 8)
}
#[test]
fn union_00_08() {
    union(0, 8)
}
#[test]
fn delta_00_09() {
    delta(0, 9)
}
#[test]
fn union_00_09() {
    union(0, 9)
}
#[test]
fn delta_00_10() {
    delta(0, 10)
}
#[test]
fn union_00_10() {
    union(0, 10)
}
#[test]
fn delta_00_11() {
    delta(0, 11)
}
#[test]
fn union_00_11() {
    union(0, 11)
}
#[test]
fn delta_00_12() {
    delta(0, 12)
}
#[test]
fn union_00_12() {
    union(0, 12)
}
#[test]
fn delta_00_13() {
    delta(0, 13)
}
#[test]
fn union_00_13() {
    union(0, 13)
}
#[test]
fn delta_00_14() {
    delta(0, 14)
}
#[test]
fn union_00_14() {
    union(0, 14)
}
#[test]
fn delta_00_15() {
    delta(0, 15)
}
#[test]
fn union_00_15() {
    union(0, 15)
}
#[test]
fn delta_00_16() {
    delta(0, 16)
}
#[test]
fn union_00_16() {
    union(0, 16)
}
#[test]
fn delta_00_17() {
    delta(0, 17)
}
#[test]
fn union_00_17() {
    union(0, 17)
}
#[test]
fn delta_00_18() {
    delta(0, 18)
}
#[test]
fn union_00_18() {
    union(0, 18)
}
#[test]
fn delta_00_19() {
    delta(0, 19)
}
#[test]
fn union_00_19() {
    union(0, 19)
}
#[test]
fn delta_00_20() {
    delta(0, 20)
}
#[test]
fn union_00_20() {
    union(0, 20)
}
#[test]
fn delta_00_21() {
    delta(0, 21)
}
#[test]
fn union_00_21() {
    union(0, 21)
}
#[test]
fn delta_00_22() {
    delta(0, 22)
}
#[test]
fn union_00_22() {
    union(0, 22)
}
#[test]
fn delta_00_23() {
    delta(0, 23)
}
#[test]
fn union_00_23() {
    union(0, 23)
}
#[test]
fn delta_00_24() {
    delta(0, 24)
}
#[test]
fn union_00_24() {
    union(0, 24)
}
#[test]
fn delta_00_25() {
    delta(0, 25)
}
#[test]
fn union_00_25() {
    union(0, 25)
}
#[test]
fn delta_00_26() {
    delta(0, 26)
}
#[test]
fn union_00_26() {
    union(0, 26)
}
#[test]
fn delta_00_27() {
    delta(0, 27)
}
#[test]
fn union_00_27() {
    union(0, 27)
}
#[test]
fn delta_00_28() {
    delta(0, 28)
}
#[test]
fn union_00_28() {
    union(0, 28)
}
#[test]
fn delta_00_29() {
    delta(0, 29)
}
#[test]
fn union_00_29() {
    union(0, 29)
}
#[test]
fn delta_00_30() {
    delta(0, 30)
}
#[test]
fn union_00_30() {
    union(0, 30)
}
#[test]
fn delta_00_31() {
    delta(0, 31)
}
#[test]
fn union_00_31() {
    union(0, 31)
}
#[test]
fn delta_00_32() {
    delta(0, 32)
}
#[test]
fn union_00_32() {
    union(0, 32)
}
#[test]
fn delta_00_33() {
    delta(0, 33)
}
#[test]
fn union_00_33() {
    union(0, 33)
}
#[test]
fn delta_00_34() {
    delta(0, 34)
}
#[test]
fn union_00_34() {
    union(0, 34)
}
#[test]
fn delta_00_35() {
    delta(0, 35)
}
#[test]
fn union_00_35() {
    union(0, 35)
}
#[test]
fn delta_00_36() {
    delta(0, 36)
}
#[test]
fn union_00_36() {
    union(0, 36)
}
#[test]
fn delta_00_37() {
    delta(0, 37)
}
#[test]
fn union_00_37() {
    union(0, 37)
}
#[test]
fn delta_00_38() {
    delta(0, 38)
}
#[test]
fn union_00_38() {
    union(0, 38)
}
#[test]
fn delta_00_39() {
    delta(0, 39)
}
#[test]
fn union_00_39() {
    union(0, 39)
}
#[test]
fn delta_00_40() {
    delta(0, 40)
}
#[test]
fn union_00_40() {
    union(0, 40)
}
#[test]
fn delta_00_41() {
    delta(0, 41)
}
#[test]
fn union_00_41() {
    union(0, 41)
}
#[test]
fn delta_00_42() {
    delta(0, 42)
}
#[test]
fn union_00_42() {
    union(0, 42)
}
#[test]
fn delta_00_43() {
    delta(0, 43)
}
#[test]
fn union_00_43() {
    union(0, 43)
}
#[test]
fn delta_00_44() {
    delta(0, 44)
}
#[test]
fn union_00_44() {
    union(0, 44)
}
#[test]
fn delta_00_45() {
    delta(0, 45)
}
#[test]
fn union_00_45() {
    union(0, 45)
}
#[test]
fn delta_00_46() {
    delta(0, 46)
}
#[test]
fn union_00_46() {
    union(0, 46)
}
#[test]
fn delta_00_47() {
    delta(0, 47)
}
#[test]
fn union_00_47() {
    union(0, 47)
}
#[test]
fn delta_00_48() {
    delta(0, 48)
}
#[test]
fn union_00_48() {
    union(0, 48)
}
#[test]
fn delta_00_49() {
    delta(0, 49)
}
#[test]
fn union_00_49() {
    union(0, 49)
}
#[test]
fn delta_00_50() {
    delta(0, 50)
}
#[test]
fn union_00_50() {
    union(0, 50)
}
#[test]
fn delta_00_51() {
    delta(0, 51)
}
#[test]
fn union_00_51() {
    union(0, 51)
}
#[test]
fn delta_00_52() {
    delta(0, 52)
}
#[test]
fn union_00_52() {
    union(0, 52)
}
#[test]
fn delta_00_53() {
    delta(0, 53)
}
#[test]
fn union_00_53() {
    union(0, 53)
}
#[test]
fn delta_00_54() {
    delta(0, 54)
}
#[test]
fn union_00_54() {
    union(0, 54)
}
#[test]
fn delta_00_55() {
    delta(0, 55)
}
#[test]
fn union_00_55() {
    union(0, 55)
}
#[test]
fn delta_00_56() {
    delta(0, 56)
}
#[test]
fn union_00_56() {
    union(0, 56)
}
#[test]
fn delta_00_57() {
    delta(0, 57)
}
#[test]
fn union_00_57() {
    union(0, 57)
}
#[test]
fn delta_00_58() {
    delta(0, 58)
}
#[test]
fn union_00_58() {
    union(0, 58)
}
#[test]
fn delta_00_59() {
    delta(0, 59)
}
#[test]
fn union_00_59() {
    union(0, 59)
}
#[test]
fn delta_00_60() {
    delta(0, 60)
}
#[test]
fn union_00_60() {
    union(0, 60)
}
#[test]
fn delta_00_61() {
    delta(0, 61)
}
#[test]
fn union_00_61() {
    union(0, 61)
}
#[test]
fn delta_00_62() {
    delta(0, 62)
}
#[test]
fn union_00_62() {
    union(0, 62)
}
#[test]
fn delta_00_63() {
    delta(0, 63)
}
#[test]
fn union_00_63() {
    union(0, 63)
}
#[test]
fn delta_01_00() {
    delta(1, 0)
}
#[test]
fn union_01_00() {
    union(1, 0)
}
#[test]
fn delta_01_01() {
    delta(1, 1)
}
#[test]
fn union_01_01() {
    union(1, 1)
}
#[test]
fn delta_01_02() {
    delta(1, 2)
}
#[test]
fn union_01_02() {
    union(1, 2)
}
#[test]
fn delta_01_03() {
    delta(1, 3)
}
#[test]
fn union_01_03() {
    union(1, 3)
}
#[test]
fn delta_01_04() {
    delta(1, 4)
}
#[test]
fn union_01_04() {
    union(1, 4)
}
#[test]
fn delta_01_05() {
    delta(1, 5)
}
#[test]
fn union_01_05() {
    union(1, 5)
}
#[test]
fn delta_01_06() {
    delta(1, 6)
}
#[test]
fn union_01_06() {
    union(1, 6)
}
#[test]
fn delta_01_07() {
    delta(1, 7)
}
#[test]
fn union_01_07() {
    union(1, 7)
}
#[test]
fn delta_01_08() {
    delta(1, 8)
}
#[test]
fn union_01_08() {
    union(1, 8)
}
#[test]
fn delta_01_09() {
    delta(1, 9)
}
#[test]
fn union_01_09() {
    union(1, 9)
}
#[test]
fn delta_01_10() {
    delta(1, 10)
}
#[test]
fn union_01_10() {
    union(1, 10)
}
#[test]
fn delta_01_11() {
    delta(1, 11)
}
#[test]
fn union_01_11() {
    union(1, 11)
}
#[test]
fn delta_01_12() {
    delta(1, 12)
}
#[test]
fn union_01_12() {
    union(1, 12)
}
#[test]
fn delta_01_13() {
    delta(1, 13)
}
#[test]
fn union_01_13() {
    union(1, 13)
}
#[test]
fn delta_01_14() {
    delta(1, 14)
}
#[test]
fn union_01_14() {
    union(1, 14)
}
#[test]
fn delta_01_15() {
    delta(1, 15)
}
#[test]
fn union_01_15() {
    union(1, 15)
}
#[test]
fn delta_01_16() {
    delta(1, 16)
}
#[test]
fn union_01_16() {
    union(1, 16)
}
#[test]
fn delta_01_17() {
    delta(1, 17)
}
#[test]
fn union_01_17() {
    union(1, 17)
}
#[test]
fn delta_01_18() {
    delta(1, 18)
}
#[test]
fn union_01_18() {
    union(1, 18)
}
#[test]
fn delta_01_19() {
    delta(1, 19)
}
#[test]
fn union_01_19() {
    union(1, 19)
}
#[test]
fn delta_01_20() {
    delta(1, 20)
}
#[test]
fn union_01_20() {
    union(1, 20)
}
#[test]
fn delta_01_21() {
    delta(1, 21)
}
#[test]
fn union_01_21() {
    union(1, 21)
}
#[test]
fn delta_01_22() {
    delta(1, 22)
}
#[test]
fn union_01_22() {
    union(1, 22)
}
#[test]
fn delta_01_23() {
    delta(1, 23)
}
#[test]
fn union_01_23() {
    union(1, 23)
}
#[test]
fn delta_01_24() {
    delta(1, 24)
}
#[test]
fn union_01_24() {
    union(1, 24)
}
#[test]
fn delta_01_25() {
    delta(1, 25)
}
#[test]
fn union_01_25() {
    union(1, 25)
}
#[test]
fn delta_01_26() {
    delta(1, 26)
}
#[test]
fn union_01_26() {
    union(1, 26)
}
#[test]
fn delta_01_27() {
    delta(1, 27)
}
#[test]
fn union_01_27() {
    union(1, 27)
}
#[test]
fn delta_01_28() {
    delta(1, 28)
}
#[test]
fn union_01_28() {
    union(1, 28)
}
#[test]
fn delta_01_29() {
    delta(1, 29)
}
#[test]
fn union_01_29() {
    union(1, 29)
}
#[test]
fn delta_01_30() {
    delta(1, 30)
}
#[test]
fn union_01_30() {
    union(1, 30)
}
#[test]
fn delta_01_31() {
    delta(1, 31)
}
#[test]
fn union_01_31() {
    union(1, 31)
}
#[test]
fn delta_01_32() {
    delta(1, 32)
}
#[test]
fn union_01_32() {
    union(1, 32)
}
#[test]
fn delta_01_33() {
    delta(1, 33)
}
#[test]
fn union_01_33() {
    union(1, 33)
}
#[test]
fn delta_01_34() {
    delta(1, 34)
}
#[test]
fn union_01_34() {
    union(1, 34)
}
#[test]
fn delta_01_35() {
    delta(1, 35)
}
#[test]
fn union_01_35() {
    union(1, 35)
}
#[test]
fn delta_01_36() {
    delta(1, 36)
}
#[test]
fn union_01_36() {
    union(1, 36)
}
#[test]
fn delta_01_37() {
    delta(1, 37)
}
#[test]
fn union_01_37() {
    union(1, 37)
}
#[test]
fn delta_01_38() {
    delta(1, 38)
}
#[test]
fn union_01_38() {
    union(1, 38)
}
#[test]
fn delta_01_39() {
    delta(1, 39)
}
#[test]
fn union_01_39() {
    union(1, 39)
}
#[test]
fn delta_01_40() {
    delta(1, 40)
}
#[test]
fn union_01_40() {
    union(1, 40)
}
#[test]
fn delta_01_41() {
    delta(1, 41)
}
#[test]
fn union_01_41() {
    union(1, 41)
}
#[test]
fn delta_01_42() {
    delta(1, 42)
}
#[test]
fn union_01_42() {
    union(1, 42)
}
#[test]
fn delta_01_43() {
    delta(1, 43)
}
#[test]
fn union_01_43() {
    union(1, 43)
}
#[test]
fn delta_01_44() {
    delta(1, 44)
}
#[test]
fn union_01_44() {
    union(1, 44)
}
#[test]
fn delta_01_45() {
    delta(1, 45)
}
#[test]
fn union_01_45() {
    union(1, 45)
}
#[test]
fn delta_01_46() {
    delta(1, 46)
}
#[test]
fn union_01_46() {
    union(1, 46)
}
#[test]
fn delta_01_47() {
    delta(1, 47)
}
#[test]
fn union_01_47() {
    union(1, 47)
}
#[test]
fn delta_01_48() {
    delta(1, 48)
}
#[test]
fn union_01_48() {
    union(1, 48)
}
#[test]
fn delta_01_49() {
    delta(1, 49)
}
#[test]
fn union_01_49() {
    union(1, 49)
}
#[test]
fn delta_01_50() {
    delta(1, 50)
}
#[test]
fn union_01_50() {
    union(1, 50)
}
#[test]
fn delta_01_51() {
    delta(1, 51)
}
#[test]
fn union_01_51() {
    union(1, 51)
}
#[test]
fn delta_01_52() {
    delta(1, 52)
}
#[test]
fn union_01_52() {
    union(1, 52)
}
#[test]
fn delta_01_53() {
    delta(1, 53)
}
#[test]
fn union_01_53() {
    union(1, 53)
}
#[test]
fn delta_01_54() {
    delta(1, 54)
}
#[test]
fn union_01_54() {
    union(1, 54)
}
#[test]
fn delta_01_55() {
    delta(1, 55)
}
#[test]
fn union_01_55() {
    union(1, 55)
}
#[test]
fn delta_01_56() {
    delta(1, 56)
}
#[test]
fn union_01_56() {
    union(1, 56)
}
#[test]
fn delta_01_57() {
    delta(1, 57)
}
#[test]
fn union_01_57() {
    union(1, 57)
}
#[test]
fn delta_01_58() {
    delta(1, 58)
}
#[test]
fn union_01_58() {
    union(1, 58)
}
#[test]
fn delta_01_59() {
    delta(1, 59)
}
#[test]
fn union_01_59() {
    union(1, 59)
}
#[test]
fn delta_01_60() {
    delta(1, 60)
}
#[test]
fn union_01_60() {
    union(1, 60)
}
#[test]
fn delta_01_61() {
    delta(1, 61)
}
#[test]
fn union_01_61() {
    union(1, 61)
}
#[test]
fn delta_01_62() {
    delta(1, 62)
}
#[test]
fn union_01_62() {
    union(1, 62)
}
#[test]
fn delta_01_63() {
    delta(1, 63)
}
#[test]
fn union_01_63() {
    union(1, 63)
}
#[test]
fn delta_02_00() {
    delta(2, 0)
}
#[test]
fn union_02_00() {
    union(2, 0)
}
#[test]
fn delta_02_01() {
    delta(2, 1)
}
#[test]
fn union_02_01() {
    union(2, 1)
}
#[test]
fn delta_02_02() {
    delta(2, 2)
}
#[test]
fn union_02_02() {
    union(2, 2)
}
#[test]
fn delta_02_03() {
    delta(2, 3)
}
#[test]
fn union_02_03() {
    union(2, 3)
}
#[test]
fn delta_02_04() {
    delta(2, 4)
}
#[test]
fn union_02_04() {
    union(2, 4)
}
#[test]
fn delta_02_05() {
    delta(2, 5)
}
#[test]
fn union_02_05() {
    union(2, 5)
}
#[test]
fn delta_02_06() {
    delta(2, 6)
}
#[test]
fn union_02_06() {
    union(2, 6)
}
#[test]
fn delta_02_07() {
    delta(2, 7)
}
#[test]
fn union_02_07() {
    union(2, 7)
}
#[test]
fn delta_02_08() {
    delta(2, 8)
}
#[test]
fn union_02_08() {
    union(2, 8)
}
#[test]
fn delta_02_09() {
    delta(2, 9)
}
#[test]
fn union_02_09() {
    union(2, 9)
}
#[test]
fn delta_02_10() {
    delta(2, 10)
}
#[test]
fn union_02_10() {
    union(2, 10)
}
#[test]
fn delta_02_11() {
    delta(2, 11)
}
#[test]
fn union_02_11() {
    union(2, 11)
}
#[test]
fn delta_02_12() {
    delta(2, 12)
}
#[test]
fn union_02_12() {
    union(2, 12)
}
#[test]
fn delta_02_13() {
    delta(2, 13)
}
#[test]
fn union_02_13() {
    union(2, 13)
}
#[test]
fn delta_02_14() {
    delta(2, 14)
}
#[test]
fn union_02_14() {
    union(2, 14)
}
#[test]
fn delta_02_15() {
    delta(2, 15)
}
#[test]
fn union_02_15() {
    union(2, 15)
}
#[test]
fn delta_02_16() {
    delta(2, 16)
}
#[test]
fn union_02_16() {
    union(2, 16)
}
#[test]
fn delta_02_17() {
    delta(2, 17)
}
#[test]
fn union_02_17() {
    union(2, 17)
}
#[test]
fn delta_02_18() {
    delta(2, 18)
}
#[test]
fn union_02_18() {
    union(2, 18)
}
#[test]
fn delta_02_19() {
    delta(2, 19)
}
#[test]
fn union_02_19() {
    union(2, 19)
}
#[test]
fn delta_02_20() {
    delta(2, 20)
}
#[test]
fn union_02_20() {
    union(2, 20)
}
#[test]
fn delta_02_21() {
    delta(2, 21)
}
#[test]
fn union_02_21() {
    union(2, 21)
}
#[test]
fn delta_02_22() {
    delta(2, 22)
}
#[test]
fn union_02_22() {
    union(2, 22)
}
#[test]
fn delta_02_23() {
    delta(2, 23)
}
#[test]
fn union_02_23() {
    union(2, 23)
}
#[test]
fn delta_02_24() {
    delta(2, 24)
}
#[test]
fn union_02_24() {
    union(2, 24)
}
#[test]
fn delta_02_25() {
    delta(2, 25)
}
#[test]
fn union_02_25() {
    union(2, 25)
}
#[test]
fn delta_02_26() {
    delta(2, 26)
}
#[test]
fn union_02_26() {
    union(2, 26)
}
#[test]
fn delta_02_27() {
    delta(2, 27)
}
#[test]
fn union_02_27() {
    union(2, 27)
}
#[test]
fn delta_02_28() {
    delta(2, 28)
}
#[test]
fn union_02_28() {
    union(2, 28)
}
#[test]
fn delta_02_29() {
    delta(2, 29)
}
#[test]
fn union_02_29() {
    union(2, 29)
}
#[test]
fn delta_02_30() {
    delta(2, 30)
}
#[test]
fn union_02_30() {
    union(2, 30)
}
#[test]
fn delta_02_31() {
    delta(2, 31)
}
#[test]
fn union_02_31() {
    union(2, 31)
}
#[test]
fn delta_02_32() {
    delta(2, 32)
}
#[test]
fn union_02_32() {
    union(2, 32)
}
#[test]
fn delta_02_33() {
    delta(2, 33)
}
#[test]
fn union_02_33() {
    union(2, 33)
}
#[test]
fn delta_02_34() {
    delta(2, 34)
}
#[test]
fn union_02_34() {
    union(2, 34)
}
#[test]
fn delta_02_35() {
    delta(2, 35)
}
#[test]
fn union_02_35() {
    union(2, 35)
}
#[test]
fn delta_02_36() {
    delta(2, 36)
}
#[test]
fn union_02_36() {
    union(2, 36)
}
#[test]
fn delta_02_37() {
    delta(2, 37)
}
#[test]
fn union_02_37() {
    union(2, 37)
}
#[test]
fn delta_02_38() {
    delta(2, 38)
}
#[test]
fn union_02_38() {
    union(2, 38)
}
#[test]
fn delta_02_39() {
    delta(2, 39)
}
#[test]
fn union_02_39() {
    union(2, 39)
}
#[test]
fn delta_02_40() {
    delta(2, 40)
}
#[test]
fn union_02_40() {
    union(2, 40)
}
#[test]
fn delta_02_41() {
    delta(2, 41)
}
#[test]
fn union_02_41() {
    union(2, 41)
}
#[test]
fn delta_02_42() {
    delta(2, 42)
}
#[test]
fn union_02_42() {
    union(2, 42)
}
#[test]
fn delta_02_43() {
    delta(2, 43)
}
#[test]
fn union_02_43() {
    union(2, 43)
}
#[test]
fn delta_02_44() {
    delta(2, 44)
}
#[test]
fn union_02_44() {
    union(2, 44)
}
#[test]
fn delta_02_45() {
    delta(2, 45)
}
#[test]
fn union_02_45() {
    union(2, 45)
}
#[test]
fn delta_02_46() {
    delta(2, 46)
}
#[test]
fn union_02_46() {
    union(2, 46)
}
#[test]
fn delta_02_47() {
    delta(2, 47)
}
#[test]
fn union_02_47() {
    union(2, 47)
}
#[test]
fn delta_02_48() {
    delta(2, 48)
}
#[test]
fn union_02_48() {
    union(2, 48)
}
#[test]
fn delta_02_49() {
    delta(2, 49)
}
#[test]
fn union_02_49() {
    union(2, 49)
}
#[test]
fn delta_02_50() {
    delta(2, 50)
}
#[test]
fn union_02_50() {
    union(2, 50)
}
#[test]
fn delta_02_51() {
    delta(2, 51)
}
#[test]
fn union_02_51() {
    union(2, 51)
}
#[test]
fn delta_02_52() {
    delta(2, 52)
}
#[test]
fn union_02_52() {
    union(2, 52)
}
#[test]
fn delta_02_53() {
    delta(2, 53)
}
#[test]
fn union_02_53() {
    union(2, 53)
}
#[test]
fn delta_02_54() {
    delta(2, 54)
}
#[test]
fn union_02_54() {
    union(2, 54)
}
#[test]
fn delta_02_55() {
    delta(2, 55)
}
#[test]
fn union_02_55() {
    union(2, 55)
}
#[test]
fn delta_02_56() {
    delta(2, 56)
}
#[test]
fn union_02_56() {
    union(2, 56)
}
#[test]
fn delta_02_57() {
    delta(2, 57)
}
#[test]
fn union_02_57() {
    union(2, 57)
}
#[test]
fn delta_02_58() {
    delta(2, 58)
}
#[test]
fn union_02_58() {
    union(2, 58)
}
#[test]
fn delta_02_59() {
    delta(2, 59)
}
#[test]
fn union_02_59() {
    union(2, 59)
}
#[test]
fn delta_02_60() {
    delta(2, 60)
}
#[test]
fn union_02_60() {
    union(2, 60)
}
#[test]
fn delta_02_61() {
    delta(2, 61)
}
#[test]
fn union_02_61() {
    union(2, 61)
}
#[test]
fn delta_02_62() {
    delta(2, 62)
}
#[test]
fn union_02_62() {
    union(2, 62)
}
#[test]
fn delta_02_63() {
    delta(2, 63)
}
#[test]
fn union_02_63() {
    union(2, 63)
}
#[test]
fn delta_03_00() {
    delta(3, 0)
}
#[test]
fn union_03_00() {
    union(3, 0)
}
#[test]
fn delta_03_01() {
    delta(3, 1)
}
#[test]
fn union_03_01() {
    union(3, 1)
}
#[test]
fn delta_03_02() {
    delta(3, 2)
}
#[test]
fn union_03_02() {
    union(3, 2)
}
#[test]
fn delta_03_03() {
    delta(3, 3)
}
#[test]
fn union_03_03() {
    union(3, 3)
}
#[test]
fn delta_03_04() {
    delta(3, 4)
}
#[test]
fn union_03_04() {
    union(3, 4)
}
#[test]
fn delta_03_05() {
    delta(3, 5)
}
#[test]
fn union_03_05() {
    union(3, 5)
}
#[test]
fn delta_03_06() {
    delta(3, 6)
}
#[test]
fn union_03_06() {
    union(3, 6)
}
#[test]
fn delta_03_07() {
    delta(3, 7)
}
#[test]
fn union_03_07() {
    union(3, 7)
}
#[test]
fn delta_03_08() {
    delta(3, 8)
}
#[test]
fn union_03_08() {
    union(3, 8)
}
#[test]
fn delta_03_09() {
    delta(3, 9)
}
#[test]
fn union_03_09() {
    union(3, 9)
}
#[test]
fn delta_03_10() {
    delta(3, 10)
}
#[test]
fn union_03_10() {
    union(3, 10)
}
#[test]
fn delta_03_11() {
    delta(3, 11)
}
#[test]
fn union_03_11() {
    union(3, 11)
}
#[test]
fn delta_03_12() {
    delta(3, 12)
}
#[test]
fn union_03_12() {
    union(3, 12)
}
#[test]
fn delta_03_13() {
    delta(3, 13)
}
#[test]
fn union_03_13() {
    union(3, 13)
}
#[test]
fn delta_03_14() {
    delta(3, 14)
}
#[test]
fn union_03_14() {
    union(3, 14)
}
#[test]
fn delta_03_15() {
    delta(3, 15)
}
#[test]
fn union_03_15() {
    union(3, 15)
}
#[test]
fn delta_03_16() {
    delta(3, 16)
}
#[test]
fn union_03_16() {
    union(3, 16)
}
#[test]
fn delta_03_17() {
    delta(3, 17)
}
#[test]
fn union_03_17() {
    union(3, 17)
}
#[test]
fn delta_03_18() {
    delta(3, 18)
}
#[test]
fn union_03_18() {
    union(3, 18)
}
#[test]
fn delta_03_19() {
    delta(3, 19)
}
#[test]
fn union_03_19() {
    union(3, 19)
}
#[test]
fn delta_03_20() {
    delta(3, 20)
}
#[test]
fn union_03_20() {
    union(3, 20)
}
#[test]
fn delta_03_21() {
    delta(3, 21)
}
#[test]
fn union_03_21() {
    union(3, 21)
}
#[test]
fn delta_03_22() {
    delta(3, 22)
}
#[test]
fn union_03_22() {
    union(3, 22)
}
#[test]
fn delta_03_23() {
    delta(3, 23)
}
#[test]
fn union_03_23() {
    union(3, 23)
}
#[test]
fn delta_03_24() {
    delta(3, 24)
}
#[test]
fn union_03_24() {
    union(3, 24)
}
#[test]
fn delta_03_25() {
    delta(3, 25)
}
#[test]
fn union_03_25() {
    union(3, 25)
}
#[test]
fn delta_03_26() {
    delta(3, 26)
}
#[test]
fn union_03_26() {
    union(3, 26)
}
#[test]
fn delta_03_27() {
    delta(3, 27)
}
#[test]
fn union_03_27() {
    union(3, 27)
}
#[test]
fn delta_03_28() {
    delta(3, 28)
}
#[test]
fn union_03_28() {
    union(3, 28)
}
#[test]
fn delta_03_29() {
    delta(3, 29)
}
#[test]
fn union_03_29() {
    union(3, 29)
}
#[test]
fn delta_03_30() {
    delta(3, 30)
}
#[test]
fn union_03_30() {
    union(3, 30)
}
#[test]
fn delta_03_31() {
    delta(3, 31)
}
#[test]
fn union_03_31() {
    union(3, 31)
}
#[test]
fn delta_03_32() {
    delta(3, 32)
}
#[test]
fn union_03_32() {
    union(3, 32)
}
#[test]
fn delta_03_33() {
    delta(3, 33)
}
#[test]
fn union_03_33() {
    union(3, 33)
}
#[test]
fn delta_03_34() {
    delta(3, 34)
}
#[test]
fn union_03_34() {
    union(3, 34)
}
#[test]
fn delta_03_35() {
    delta(3, 35)
}
#[test]
fn union_03_35() {
    union(3, 35)
}
#[test]
fn delta_03_36() {
    delta(3, 36)
}
#[test]
fn union_03_36() {
    union(3, 36)
}
#[test]
fn delta_03_37() {
    delta(3, 37)
}
#[test]
fn union_03_37() {
    union(3, 37)
}
#[test]
fn delta_03_38() {
    delta(3, 38)
}
#[test]
fn union_03_38() {
    union(3, 38)
}
#[test]
fn delta_03_39() {
    delta(3, 39)
}
#[test]
fn union_03_39() {
    union(3, 39)
}
#[test]
fn delta_03_40() {
    delta(3, 40)
}
#[test]
fn union_03_40() {
    union(3, 40)
}
#[test]
fn delta_03_41() {
    delta(3, 41)
}
#[test]
fn union_03_41() {
    union(3, 41)
}
#[test]
fn delta_03_42() {
    delta(3, 42)
}
#[test]
fn union_03_42() {
    union(3, 42)
}
#[test]
fn delta_03_43() {
    delta(3, 43)
}
#[test]
fn union_03_43() {
    union(3, 43)
}
#[test]
fn delta_03_44() {
    delta(3, 44)
}
#[test]
fn union_03_44() {
    union(3, 44)
}
#[test]
fn delta_03_45() {
    delta(3, 45)
}
#[test]
fn union_03_45() {
    union(3, 45)
}
#[test]
fn delta_03_46() {
    delta(3, 46)
}
#[test]
fn union_03_46() {
    union(3, 46)
}
#[test]
fn delta_03_47() {
    delta(3, 47)
}
#[test]
fn union_03_47() {
    union(3, 47)
}
#[test]
fn delta_03_48() {
    delta(3, 48)
}
#[test]
fn union_03_48() {
    union(3, 48)
}
#[test]
fn delta_03_49() {
    delta(3, 49)
}
#[test]
fn union_03_49() {
    union(3, 49)
}
#[test]
fn delta_03_50() {
    delta(3, 50)
}
#[test]
fn union_03_50() {
    union(3, 50)
}
#[test]
fn delta_03_51() {
    delta(3, 51)
}
#[test]
fn union_03_51() {
    union(3, 51)
}
#[test]
fn delta_03_52() {
    delta(3, 52)
}
#[test]
fn union_03_52() {
    union(3, 52)
}
#[test]
fn delta_03_53() {
    delta(3, 53)
}
#[test]
fn union_03_53() {
    union(3, 53)
}
#[test]
fn delta_03_54() {
    delta(3, 54)
}
#[test]
fn union_03_54() {
    union(3, 54)
}
#[test]
fn delta_03_55() {
    delta(3, 55)
}
#[test]
fn union_03_55() {
    union(3, 55)
}
#[test]
fn delta_03_56() {
    delta(3, 56)
}
#[test]
fn union_03_56() {
    union(3, 56)
}
#[test]
fn delta_03_57() {
    delta(3, 57)
}
#[test]
fn union_03_57() {
    union(3, 57)
}
#[test]
fn delta_03_58() {
    delta(3, 58)
}
#[test]
fn union_03_58() {
    union(3, 58)
}
#[test]
fn delta_03_59() {
    delta(3, 59)
}
#[test]
fn union_03_59() {
    union(3, 59)
}
#[test]
fn delta_03_60() {
    delta(3, 60)
}
#[test]
fn union_03_60() {
    union(3, 60)
}
#[test]
fn delta_03_61() {
    delta(3, 61)
}
#[test]
fn union_03_61() {
    union(3, 61)
}
#[test]
fn delta_03_62() {
    delta(3, 62)
}
#[test]
fn union_03_62() {
    union(3, 62)
}
#[test]
fn delta_03_63() {
    delta(3, 63)
}
#[test]
fn union_03_63() {
    union(3, 63)
}
#[test]
fn delta_04_00() {
    delta(4, 0)
}
#[test]
fn union_04_00() {
    union(4, 0)
}
#[test]
fn delta_04_01() {
    delta(4, 1)
}
#[test]
fn union_04_01() {
    union(4, 1)
}
#[test]
fn delta_04_02() {
    delta(4, 2)
}
#[test]
fn union_04_02() {
    union(4, 2)
}
#[test]
fn delta_04_03() {
    delta(4, 3)
}
#[test]
fn union_04_03() {
    union(4, 3)
}
#[test]
fn delta_04_04() {
    delta(4, 4)
}
#[test]
fn union_04_04() {
    union(4, 4)
}
#[test]
fn delta_04_05() {
    delta(4, 5)
}
#[test]
fn union_04_05() {
    union(4, 5)
}
#[test]
fn delta_04_06() {
    delta(4, 6)
}
#[test]
fn union_04_06() {
    union(4, 6)
}
#[test]
fn delta_04_07() {
    delta(4, 7)
}
#[test]
fn union_04_07() {
    union(4, 7)
}
#[test]
fn delta_04_08() {
    delta(4, 8)
}
#[test]
fn union_04_08() {
    union(4, 8)
}
#[test]
fn delta_04_09() {
    delta(4, 9)
}
#[test]
fn union_04_09() {
    union(4, 9)
}
#[test]
fn delta_04_10() {
    delta(4, 10)
}
#[test]
fn union_04_10() {
    union(4, 10)
}
#[test]
fn delta_04_11() {
    delta(4, 11)
}
#[test]
fn union_04_11() {
    union(4, 11)
}
#[test]
fn delta_04_12() {
    delta(4, 12)
}
#[test]
fn union_04_12() {
    union(4, 12)
}
#[test]
fn delta_04_13() {
    delta(4, 13)
}
#[test]
fn union_04_13() {
    union(4, 13)
}
#[test]
fn delta_04_14() {
    delta(4, 14)
}
#[test]
fn union_04_14() {
    union(4, 14)
}
#[test]
fn delta_04_15() {
    delta(4, 15)
}
#[test]
fn union_04_15() {
    union(4, 15)
}
#[test]
fn delta_04_16() {
    delta(4, 16)
}
#[test]
fn union_04_16() {
    union(4, 16)
}
#[test]
fn delta_04_17() {
    delta(4, 17)
}
#[test]
fn union_04_17() {
    union(4, 17)
}
#[test]
fn delta_04_18() {
    delta(4, 18)
}
#[test]
fn union_04_18() {
    union(4, 18)
}
#[test]
fn delta_04_19() {
    delta(4, 19)
}
#[test]
fn union_04_19() {
    union(4, 19)
}
#[test]
fn delta_04_20() {
    delta(4, 20)
}
#[test]
fn union_04_20() {
    union(4, 20)
}
#[test]
fn delta_04_21() {
    delta(4, 21)
}
#[test]
fn union_04_21() {
    union(4, 21)
}
#[test]
fn delta_04_22() {
    delta(4, 22)
}
#[test]
fn union_04_22() {
    union(4, 22)
}
#[test]
fn delta_04_23() {
    delta(4, 23)
}
#[test]
fn union_04_23() {
    union(4, 23)
}
#[test]
fn delta_04_24() {
    delta(4, 24)
}
#[test]
fn union_04_24() {
    union(4, 24)
}
#[test]
fn delta_04_25() {
    delta(4, 25)
}
#[test]
fn union_04_25() {
    union(4, 25)
}
#[test]
fn delta_04_26() {
    delta(4, 26)
}
#[test]
fn union_04_26() {
    union(4, 26)
}
#[test]
fn delta_04_27() {
    delta(4, 27)
}
#[test]
fn union_04_27() {
    union(4, 27)
}
#[test]
fn delta_04_28() {
    delta(4, 28)
}
#[test]
fn union_04_28() {
    union(4, 28)
}
#[test]
fn delta_04_29() {
    delta(4, 29)
}
#[test]
fn union_04_29() {
    union(4, 29)
}
#[test]
fn delta_04_30() {
    delta(4, 30)
}
#[test]
fn union_04_30() {
    union(4, 30)
}
#[test]
fn delta_04_31() {
    delta(4, 31)
}
#[test]
fn union_04_31() {
    union(4, 31)
}
#[test]
fn delta_04_32() {
    delta(4, 32)
}
#[test]
fn union_04_32() {
    union(4, 32)
}
#[test]
fn delta_04_33() {
    delta(4, 33)
}
#[test]
fn union_04_33() {
    union(4, 33)
}
#[test]
fn delta_04_34() {
    delta(4, 34)
}
#[test]
fn union_04_34() {
    union(4, 34)
}
#[test]
fn delta_04_35() {
    delta(4, 35)
}
#[test]
fn union_04_35() {
    union(4, 35)
}
#[test]
fn delta_04_36() {
    delta(4, 36)
}
#[test]
fn union_04_36() {
    union(4, 36)
}
#[test]
fn delta_04_37() {
    delta(4, 37)
}
#[test]
fn union_04_37() {
    union(4, 37)
}
#[test]
fn delta_04_38() {
    delta(4, 38)
}
#[test]
fn union_04_38() {
    union(4, 38)
}
#[test]
fn delta_04_39() {
    delta(4, 39)
}
#[test]
fn union_04_39() {
    union(4, 39)
}
#[test]
fn delta_04_40() {
    delta(4, 40)
}
#[test]
fn union_04_40() {
    union(4, 40)
}
#[test]
fn delta_04_41() {
    delta(4, 41)
}
#[test]
fn union_04_41() {
    union(4, 41)
}
#[test]
fn delta_04_42() {
    delta(4, 42)
}
#[test]
fn union_04_42() {
    union(4, 42)
}
#[test]
fn delta_04_43() {
    delta(4, 43)
}
#[test]
fn union_04_43() {
    union(4, 43)
}
#[test]
fn delta_04_44() {
    delta(4, 44)
}
#[test]
fn union_04_44() {
    union(4, 44)
}
#[test]
fn delta_04_45() {
    delta(4, 45)
}
#[test]
fn union_04_45() {
    union(4, 45)
}
#[test]
fn delta_04_46() {
    delta(4, 46)
}
#[test]
fn union_04_46() {
    union(4, 46)
}
#[test]
fn delta_04_47() {
    delta(4, 47)
}
#[test]
fn union_04_47() {
    union(4, 47)
}
#[test]
fn delta_04_48() {
    delta(4, 48)
}
#[test]
fn union_04_48() {
    union(4, 48)
}
#[test]
fn delta_04_49() {
    delta(4, 49)
}
#[test]
fn union_04_49() {
    union(4, 49)
}
#[test]
fn delta_04_50() {
    delta(4, 50)
}
#[test]
fn union_04_50() {
    union(4, 50)
}
#[test]
fn delta_04_51() {
    delta(4, 51)
}
#[test]
fn union_04_51() {
    union(4, 51)
}
#[test]
fn delta_04_52() {
    delta(4, 52)
}
#[test]
fn union_04_52() {
    union(4, 52)
}
#[test]
fn delta_04_53() {
    delta(4, 53)
}
#[test]
fn union_04_53() {
    union(4, 53)
}
#[test]
fn delta_04_54() {
    delta(4, 54)
}
#[test]
fn union_04_54() {
    union(4, 54)
}
#[test]
fn delta_04_55() {
    delta(4, 55)
}
#[test]
fn union_04_55() {
    union(4, 55)
}
#[test]
fn delta_04_56() {
    delta(4, 56)
}
#[test]
fn union_04_56() {
    union(4, 56)
}
#[test]
fn delta_04_57() {
    delta(4, 57)
}
#[test]
fn union_04_57() {
    union(4, 57)
}
#[test]
fn delta_04_58() {
    delta(4, 58)
}
#[test]
fn union_04_58() {
    union(4, 58)
}
#[test]
fn delta_04_59() {
    delta(4, 59)
}
#[test]
fn union_04_59() {
    union(4, 59)
}
#[test]
fn delta_04_60() {
    delta(4, 60)
}
#[test]
fn union_04_60() {
    union(4, 60)
}
#[test]
fn delta_04_61() {
    delta(4, 61)
}
#[test]
fn union_04_61() {
    union(4, 61)
}
#[test]
fn delta_04_62() {
    delta(4, 62)
}
#[test]
fn union_04_62() {
    union(4, 62)
}
#[test]
fn delta_04_63() {
    delta(4, 63)
}
#[test]
fn union_04_63() {
    union(4, 63)
}
#[test]
fn delta_05_00() {
    delta(5, 0)
}
#[test]
fn union_05_00() {
    union(5, 0)
}
#[test]
fn delta_05_01() {
    delta(5, 1)
}
#[test]
fn union_05_01() {
    union(5, 1)
}
#[test]
fn delta_05_02() {
    delta(5, 2)
}
#[test]
fn union_05_02() {
    union(5, 2)
}
#[test]
fn delta_05_03() {
    delta(5, 3)
}
#[test]
fn union_05_03() {
    union(5, 3)
}
#[test]
fn delta_05_04() {
    delta(5, 4)
}
#[test]
fn union_05_04() {
    union(5, 4)
}
#[test]
fn delta_05_05() {
    delta(5, 5)
}
#[test]
fn union_05_05() {
    union(5, 5)
}
#[test]
fn delta_05_06() {
    delta(5, 6)
}
#[test]
fn union_05_06() {
    union(5, 6)
}
#[test]
fn delta_05_07() {
    delta(5, 7)
}
#[test]
fn union_05_07() {
    union(5, 7)
}
#[test]
fn delta_05_08() {
    delta(5, 8)
}
#[test]
fn union_05_08() {
    union(5, 8)
}
#[test]
fn delta_05_09() {
    delta(5, 9)
}
#[test]
fn union_05_09() {
    union(5, 9)
}
#[test]
fn delta_05_10() {
    delta(5, 10)
}
#[test]
fn union_05_10() {
    union(5, 10)
}
#[test]
fn delta_05_11() {
    delta(5, 11)
}
#[test]
fn union_05_11() {
    union(5, 11)
}
#[test]
fn delta_05_12() {
    delta(5, 12)
}
#[test]
fn union_05_12() {
    union(5, 12)
}
#[test]
fn delta_05_13() {
    delta(5, 13)
}
#[test]
fn union_05_13() {
    union(5, 13)
}
#[test]
fn delta_05_14() {
    delta(5, 14)
}
#[test]
fn union_05_14() {
    union(5, 14)
}
#[test]
fn delta_05_15() {
    delta(5, 15)
}
#[test]
fn union_05_15() {
    union(5, 15)
}
#[test]
fn delta_05_16() {
    delta(5, 16)
}
#[test]
fn union_05_16() {
    union(5, 16)
}
#[test]
fn delta_05_17() {
    delta(5, 17)
}
#[test]
fn union_05_17() {
    union(5, 17)
}
#[test]
fn delta_05_18() {
    delta(5, 18)
}
#[test]
fn union_05_18() {
    union(5, 18)
}
#[test]
fn delta_05_19() {
    delta(5, 19)
}
#[test]
fn union_05_19() {
    union(5, 19)
}
#[test]
fn delta_05_20() {
    delta(5, 20)
}
#[test]
fn union_05_20() {
    union(5, 20)
}
#[test]
fn delta_05_21() {
    delta(5, 21)
}
#[test]
fn union_05_21() {
    union(5, 21)
}
#[test]
fn delta_05_22() {
    delta(5, 22)
}
#[test]
fn union_05_22() {
    union(5, 22)
}
#[test]
fn delta_05_23() {
    delta(5, 23)
}
#[test]
fn union_05_23() {
    union(5, 23)
}
#[test]
fn delta_05_24() {
    delta(5, 24)
}
#[test]
fn union_05_24() {
    union(5, 24)
}
#[test]
fn delta_05_25() {
    delta(5, 25)
}
#[test]
fn union_05_25() {
    union(5, 25)
}
#[test]
fn delta_05_26() {
    delta(5, 26)
}
#[test]
fn union_05_26() {
    union(5, 26)
}
#[test]
fn delta_05_27() {
    delta(5, 27)
}
#[test]
fn union_05_27() {
    union(5, 27)
}
#[test]
fn delta_05_28() {
    delta(5, 28)
}
#[test]
fn union_05_28() {
    union(5, 28)
}
#[test]
fn delta_05_29() {
    delta(5, 29)
}
#[test]
fn union_05_29() {
    union(5, 29)
}
#[test]
fn delta_05_30() {
    delta(5, 30)
}
#[test]
fn union_05_30() {
    union(5, 30)
}
#[test]
fn delta_05_31() {
    delta(5, 31)
}
#[test]
fn union_05_31() {
    union(5, 31)
}
#[test]
fn delta_05_32() {
    delta(5, 32)
}
#[test]
fn union_05_32() {
    union(5, 32)
}
#[test]
fn delta_05_33() {
    delta(5, 33)
}
#[test]
fn union_05_33() {
    union(5, 33)
}
#[test]
fn delta_05_34() {
    delta(5, 34)
}
#[test]
fn union_05_34() {
    union(5, 34)
}
#[test]
fn delta_05_35() {
    delta(5, 35)
}
#[test]
fn union_05_35() {
    union(5, 35)
}
#[test]
fn delta_05_36() {
    delta(5, 36)
}
#[test]
fn union_05_36() {
    union(5, 36)
}
#[test]
fn delta_05_37() {
    delta(5, 37)
}
#[test]
fn union_05_37() {
    union(5, 37)
}
#[test]
fn delta_05_38() {
    delta(5, 38)
}
#[test]
fn union_05_38() {
    union(5, 38)
}
#[test]
fn delta_05_39() {
    delta(5, 39)
}
#[test]
fn union_05_39() {
    union(5, 39)
}
#[test]
fn delta_05_40() {
    delta(5, 40)
}
#[test]
fn union_05_40() {
    union(5, 40)
}
#[test]
fn delta_05_41() {
    delta(5, 41)
}
#[test]
fn union_05_41() {
    union(5, 41)
}
#[test]
fn delta_05_42() {
    delta(5, 42)
}
#[test]
fn union_05_42() {
    union(5, 42)
}
#[test]
fn delta_05_43() {
    delta(5, 43)
}
#[test]
fn union_05_43() {
    union(5, 43)
}
#[test]
fn delta_05_44() {
    delta(5, 44)
}
#[test]
fn union_05_44() {
    union(5, 44)
}
#[test]
fn delta_05_45() {
    delta(5, 45)
}
#[test]
fn union_05_45() {
    union(5, 45)
}
#[test]
fn delta_05_46() {
    delta(5, 46)
}
#[test]
fn union_05_46() {
    union(5, 46)
}
#[test]
fn delta_05_47() {
    delta(5, 47)
}
#[test]
fn union_05_47() {
    union(5, 47)
}
#[test]
fn delta_05_48() {
    delta(5, 48)
}
#[test]
fn union_05_48() {
    union(5, 48)
}
#[test]
fn delta_05_49() {
    delta(5, 49)
}
#[test]
fn union_05_49() {
    union(5, 49)
}
#[test]
fn delta_05_50() {
    delta(5, 50)
}
#[test]
fn union_05_50() {
    union(5, 50)
}
#[test]
fn delta_05_51() {
    delta(5, 51)
}
#[test]
fn union_05_51() {
    union(5, 51)
}
#[test]
fn delta_05_52() {
    delta(5, 52)
}
#[test]
fn union_05_52() {
    union(5, 52)
}
#[test]
fn delta_05_53() {
    delta(5, 53)
}
#[test]
fn union_05_53() {
    union(5, 53)
}
#[test]
fn delta_05_54() {
    delta(5, 54)
}
#[test]
fn union_05_54() {
    union(5, 54)
}
#[test]
fn delta_05_55() {
    delta(5, 55)
}
#[test]
fn union_05_55() {
    union(5, 55)
}
#[test]
fn delta_05_56() {
    delta(5, 56)
}
#[test]
fn union_05_56() {
    union(5, 56)
}
#[test]
fn delta_05_57() {
    delta(5, 57)
}
#[test]
fn union_05_57() {
    union(5, 57)
}
#[test]
fn delta_05_58() {
    delta(5, 58)
}
#[test]
fn union_05_58() {
    union(5, 58)
}
#[test]
fn delta_05_59() {
    delta(5, 59)
}
#[test]
fn union_05_59() {
    union(5, 59)
}
#[test]
fn delta_05_60() {
    delta(5, 60)
}
#[test]
fn union_05_60() {
    union(5, 60)
}
#[test]
fn delta_05_61() {
    delta(5, 61)
}
#[test]
fn union_05_61() {
    union(5, 61)
}
#[test]
fn delta_05_62() {
    delta(5, 62)
}
#[test]
fn union_05_62() {
    union(5, 62)
}
#[test]
fn delta_05_63() {
    delta(5, 63)
}
#[test]
fn union_05_63() {
    union(5, 63)
}
#[test]
fn delta_06_00() {
    delta(6, 0)
}
#[test]
fn union_06_00() {
    union(6, 0)
}
#[test]
fn delta_06_01() {
    delta(6, 1)
}
#[test]
fn union_06_01() {
    union(6, 1)
}
#[test]
fn delta_06_02() {
    delta(6, 2)
}
#[test]
fn union_06_02() {
    union(6, 2)
}
#[test]
fn delta_06_03() {
    delta(6, 3)
}
#[test]
fn union_06_03() {
    union(6, 3)
}
#[test]
fn delta_06_04() {
    delta(6, 4)
}
#[test]
fn union_06_04() {
    union(6, 4)
}
#[test]
fn delta_06_05() {
    delta(6, 5)
}
#[test]
fn union_06_05() {
    union(6, 5)
}
#[test]
fn delta_06_06() {
    delta(6, 6)
}
#[test]
fn union_06_06() {
    union(6, 6)
}
#[test]
fn delta_06_07() {
    delta(6, 7)
}
#[test]
fn union_06_07() {
    union(6, 7)
}
#[test]
fn delta_06_08() {
    delta(6, 8)
}
#[test]
fn union_06_08() {
    union(6, 8)
}
#[test]
fn delta_06_09() {
    delta(6, 9)
}
#[test]
fn union_06_09() {
    union(6, 9)
}
#[test]
fn delta_06_10() {
    delta(6, 10)
}
#[test]
fn union_06_10() {
    union(6, 10)
}
#[test]
fn delta_06_11() {
    delta(6, 11)
}
#[test]
fn union_06_11() {
    union(6, 11)
}
#[test]
fn delta_06_12() {
    delta(6, 12)
}
#[test]
fn union_06_12() {
    union(6, 12)
}
#[test]
fn delta_06_13() {
    delta(6, 13)
}
#[test]
fn union_06_13() {
    union(6, 13)
}
#[test]
fn delta_06_14() {
    delta(6, 14)
}
#[test]
fn union_06_14() {
    union(6, 14)
}
#[test]
fn delta_06_15() {
    delta(6, 15)
}
#[test]
fn union_06_15() {
    union(6, 15)
}
#[test]
fn delta_06_16() {
    delta(6, 16)
}
#[test]
fn union_06_16() {
    union(6, 16)
}
#[test]
fn delta_06_17() {
    delta(6, 17)
}
#[test]
fn union_06_17() {
    union(6, 17)
}
#[test]
fn delta_06_18() {
    delta(6, 18)
}
#[test]
fn union_06_18() {
    union(6, 18)
}
#[test]
fn delta_06_19() {
    delta(6, 19)
}
#[test]
fn union_06_19() {
    union(6, 19)
}
#[test]
fn delta_06_20() {
    delta(6, 20)
}
#[test]
fn union_06_20() {
    union(6, 20)
}
#[test]
fn delta_06_21() {
    delta(6, 21)
}
#[test]
fn union_06_21() {
    union(6, 21)
}
#[test]
fn delta_06_22() {
    delta(6, 22)
}
#[test]
fn union_06_22() {
    union(6, 22)
}
#[test]
fn delta_06_23() {
    delta(6, 23)
}
#[test]
fn union_06_23() {
    union(6, 23)
}
#[test]
fn delta_06_24() {
    delta(6, 24)
}
#[test]
fn union_06_24() {
    union(6, 24)
}
#[test]
fn delta_06_25() {
    delta(6, 25)
}
#[test]
fn union_06_25() {
    union(6, 25)
}
#[test]
fn delta_06_26() {
    delta(6, 26)
}
#[test]
fn union_06_26() {
    union(6, 26)
}
#[test]
fn delta_06_27() {
    delta(6, 27)
}
#[test]
fn union_06_27() {
    union(6, 27)
}
#[test]
fn delta_06_28() {
    delta(6, 28)
}
#[test]
fn union_06_28() {
    union(6, 28)
}
#[test]
fn delta_06_29() {
    delta(6, 29)
}
#[test]
fn union_06_29() {
    union(6, 29)
}
#[test]
fn delta_06_30() {
    delta(6, 30)
}
#[test]
fn union_06_30() {
    union(6, 30)
}
#[test]
fn delta_06_31() {
    delta(6, 31)
}
#[test]
fn union_06_31() {
    union(6, 31)
}
#[test]
fn delta_06_32() {
    delta(6, 32)
}
#[test]
fn union_06_32() {
    union(6, 32)
}
#[test]
fn delta_06_33() {
    delta(6, 33)
}
#[test]
fn union_06_33() {
    union(6, 33)
}
#[test]
fn delta_06_34() {
    delta(6, 34)
}
#[test]
fn union_06_34() {
    union(6, 34)
}
#[test]
fn delta_06_35() {
    delta(6, 35)
}
#[test]
fn union_06_35() {
    union(6, 35)
}
#[test]
fn delta_06_36() {
    delta(6, 36)
}
#[test]
fn union_06_36() {
    union(6, 36)
}
#[test]
fn delta_06_37() {
    delta(6, 37)
}
#[test]
fn union_06_37() {
    union(6, 37)
}
#[test]
fn delta_06_38() {
    delta(6, 38)
}
#[test]
fn union_06_38() {
    union(6, 38)
}
#[test]
fn delta_06_39() {
    delta(6, 39)
}
#[test]
fn union_06_39() {
    union(6, 39)
}
#[test]
fn delta_06_40() {
    delta(6, 40)
}
#[test]
fn union_06_40() {
    union(6, 40)
}
#[test]
fn delta_06_41() {
    delta(6, 41)
}
#[test]
fn union_06_41() {
    union(6, 41)
}
#[test]
fn delta_06_42() {
    delta(6, 42)
}
#[test]
fn union_06_42() {
    union(6, 42)
}
#[test]
fn delta_06_43() {
    delta(6, 43)
}
#[test]
fn union_06_43() {
    union(6, 43)
}
#[test]
fn delta_06_44() {
    delta(6, 44)
}
#[test]
fn union_06_44() {
    union(6, 44)
}
#[test]
fn delta_06_45() {
    delta(6, 45)
}
#[test]
fn union_06_45() {
    union(6, 45)
}
#[test]
fn delta_06_46() {
    delta(6, 46)
}
#[test]
fn union_06_46() {
    union(6, 46)
}
#[test]
fn delta_06_47() {
    delta(6, 47)
}
#[test]
fn union_06_47() {
    union(6, 47)
}
#[test]
fn delta_06_48() {
    delta(6, 48)
}
#[test]
fn union_06_48() {
    union(6, 48)
}
#[test]
fn delta_06_49() {
    delta(6, 49)
}
#[test]
fn union_06_49() {
    union(6, 49)
}
#[test]
fn delta_06_50() {
    delta(6, 50)
}
#[test]
fn union_06_50() {
    union(6, 50)
}
#[test]
fn delta_06_51() {
    delta(6, 51)
}
#[test]
fn union_06_51() {
    union(6, 51)
}
#[test]
fn delta_06_52() {
    delta(6, 52)
}
#[test]
fn union_06_52() {
    union(6, 52)
}
#[test]
fn delta_06_53() {
    delta(6, 53)
}
#[test]
fn union_06_53() {
    union(6, 53)
}
#[test]
fn delta_06_54() {
    delta(6, 54)
}
#[test]
fn union_06_54() {
    union(6, 54)
}
#[test]
fn delta_06_55() {
    delta(6, 55)
}
#[test]
fn union_06_55() {
    union(6, 55)
}
#[test]
fn delta_06_56() {
    delta(6, 56)
}
#[test]
fn union_06_56() {
    union(6, 56)
}
#[test]
fn delta_06_57() {
    delta(6, 57)
}
#[test]
fn union_06_57() {
    union(6, 57)
}
#[test]
fn delta_06_58() {
    delta(6, 58)
}
#[test]
fn union_06_58() {
    union(6, 58)
}
#[test]
fn delta_06_59() {
    delta(6, 59)
}
#[test]
fn union_06_59() {
    union(6, 59)
}
#[test]
fn delta_06_60() {
    delta(6, 60)
}
#[test]
fn union_06_60() {
    union(6, 60)
}
#[test]
fn delta_06_61() {
    delta(6, 61)
}
#[test]
fn union_06_61() {
    union(6, 61)
}
#[test]
fn delta_06_62() {
    delta(6, 62)
}
#[test]
fn union_06_62() {
    union(6, 62)
}
#[test]
fn delta_06_63() {
    delta(6, 63)
}
#[test]
fn union_06_63() {
    union(6, 63)
}
#[test]
fn delta_07_00() {
    delta(7, 0)
}
#[test]
fn union_07_00() {
    union(7, 0)
}
#[test]
fn delta_07_01() {
    delta(7, 1)
}
#[test]
fn union_07_01() {
    union(7, 1)
}
#[test]
fn delta_07_02() {
    delta(7, 2)
}
#[test]
fn union_07_02() {
    union(7, 2)
}
#[test]
fn delta_07_03() {
    delta(7, 3)
}
#[test]
fn union_07_03() {
    union(7, 3)
}
#[test]
fn delta_07_04() {
    delta(7, 4)
}
#[test]
fn union_07_04() {
    union(7, 4)
}
#[test]
fn delta_07_05() {
    delta(7, 5)
}
#[test]
fn union_07_05() {
    union(7, 5)
}
#[test]
fn delta_07_06() {
    delta(7, 6)
}
#[test]
fn union_07_06() {
    union(7, 6)
}
#[test]
fn delta_07_07() {
    delta(7, 7)
}
#[test]
fn union_07_07() {
    union(7, 7)
}
#[test]
fn delta_07_08() {
    delta(7, 8)
}
#[test]
fn union_07_08() {
    union(7, 8)
}
#[test]
fn delta_07_09() {
    delta(7, 9)
}
#[test]
fn union_07_09() {
    union(7, 9)
}
#[test]
fn delta_07_10() {
    delta(7, 10)
}
#[test]
fn union_07_10() {
    union(7, 10)
}
#[test]
fn delta_07_11() {
    delta(7, 11)
}
#[test]
fn union_07_11() {
    union(7, 11)
}
#[test]
fn delta_07_12() {
    delta(7, 12)
}
#[test]
fn union_07_12() {
    union(7, 12)
}
#[test]
fn delta_07_13() {
    delta(7, 13)
}
#[test]
fn union_07_13() {
    union(7, 13)
}
#[test]
fn delta_07_14() {
    delta(7, 14)
}
#[test]
fn union_07_14() {
    union(7, 14)
}
#[test]
fn delta_07_15() {
    delta(7, 15)
}
#[test]
fn union_07_15() {
    union(7, 15)
}
#[test]
fn delta_07_16() {
    delta(7, 16)
}
#[test]
fn union_07_16() {
    union(7, 16)
}
#[test]
fn delta_07_17() {
    delta(7, 17)
}
#[test]
fn union_07_17() {
    union(7, 17)
}
#[test]
fn delta_07_18() {
    delta(7, 18)
}
#[test]
fn union_07_18() {
    union(7, 18)
}
#[test]
fn delta_07_19() {
    delta(7, 19)
}
#[test]
fn union_07_19() {
    union(7, 19)
}
#[test]
fn delta_07_20() {
    delta(7, 20)
}
#[test]
fn union_07_20() {
    union(7, 20)
}
#[test]
fn delta_07_21() {
    delta(7, 21)
}
#[test]
fn union_07_21() {
    union(7, 21)
}
#[test]
fn delta_07_22() {
    delta(7, 22)
}
#[test]
fn union_07_22() {
    union(7, 22)
}
#[test]
fn delta_07_23() {
    delta(7, 23)
}
#[test]
fn union_07_23() {
    union(7, 23)
}
#[test]
fn delta_07_24() {
    delta(7, 24)
}
#[test]
fn union_07_24() {
    union(7, 24)
}
#[test]
fn delta_07_25() {
    delta(7, 25)
}
#[test]
fn union_07_25() {
    union(7, 25)
}
#[test]
fn delta_07_26() {
    delta(7, 26)
}
#[test]
fn union_07_26() {
    union(7, 26)
}
#[test]
fn delta_07_27() {
    delta(7, 27)
}
#[test]
fn union_07_27() {
    union(7, 27)
}
#[test]
fn delta_07_28() {
    delta(7, 28)
}
#[test]
fn union_07_28() {
    union(7, 28)
}
#[test]
fn delta_07_29() {
    delta(7, 29)
}
#[test]
fn union_07_29() {
    union(7, 29)
}
#[test]
fn delta_07_30() {
    delta(7, 30)
}
#[test]
fn union_07_30() {
    union(7, 30)
}
#[test]
fn delta_07_31() {
    delta(7, 31)
}
#[test]
fn union_07_31() {
    union(7, 31)
}
#[test]
fn delta_07_32() {
    delta(7, 32)
}
#[test]
fn union_07_32() {
    union(7, 32)
}
#[test]
fn delta_07_33() {
    delta(7, 33)
}
#[test]
fn union_07_33() {
    union(7, 33)
}
#[test]
fn delta_07_34() {
    delta(7, 34)
}
#[test]
fn union_07_34() {
    union(7, 34)
}
#[test]
fn delta_07_35() {
    delta(7, 35)
}
#[test]
fn union_07_35() {
    union(7, 35)
}
#[test]
fn delta_07_36() {
    delta(7, 36)
}
#[test]
fn union_07_36() {
    union(7, 36)
}
#[test]
fn delta_07_37() {
    delta(7, 37)
}
#[test]
fn union_07_37() {
    union(7, 37)
}
#[test]
fn delta_07_38() {
    delta(7, 38)
}
#[test]
fn union_07_38() {
    union(7, 38)
}
#[test]
fn delta_07_39() {
    delta(7, 39)
}
#[test]
fn union_07_39() {
    union(7, 39)
}
#[test]
fn delta_07_40() {
    delta(7, 40)
}
#[test]
fn union_07_40() {
    union(7, 40)
}
#[test]
fn delta_07_41() {
    delta(7, 41)
}
#[test]
fn union_07_41() {
    union(7, 41)
}
#[test]
fn delta_07_42() {
    delta(7, 42)
}
#[test]
fn union_07_42() {
    union(7, 42)
}
#[test]
fn delta_07_43() {
    delta(7, 43)
}
#[test]
fn union_07_43() {
    union(7, 43)
}
#[test]
fn delta_07_44() {
    delta(7, 44)
}
#[test]
fn union_07_44() {
    union(7, 44)
}
#[test]
fn delta_07_45() {
    delta(7, 45)
}
#[test]
fn union_07_45() {
    union(7, 45)
}
#[test]
fn delta_07_46() {
    delta(7, 46)
}
#[test]
fn union_07_46() {
    union(7, 46)
}
#[test]
fn delta_07_47() {
    delta(7, 47)
}
#[test]
fn union_07_47() {
    union(7, 47)
}
#[test]
fn delta_07_48() {
    delta(7, 48)
}
#[test]
fn union_07_48() {
    union(7, 48)
}
#[test]
fn delta_07_49() {
    delta(7, 49)
}
#[test]
fn union_07_49() {
    union(7, 49)
}
#[test]
fn delta_07_50() {
    delta(7, 50)
}
#[test]
fn union_07_50() {
    union(7, 50)
}
#[test]
fn delta_07_51() {
    delta(7, 51)
}
#[test]
fn union_07_51() {
    union(7, 51)
}
#[test]
fn delta_07_52() {
    delta(7, 52)
}
#[test]
fn union_07_52() {
    union(7, 52)
}
#[test]
fn delta_07_53() {
    delta(7, 53)
}
#[test]
fn union_07_53() {
    union(7, 53)
}
#[test]
fn delta_07_54() {
    delta(7, 54)
}
#[test]
fn union_07_54() {
    union(7, 54)
}
#[test]
fn delta_07_55() {
    delta(7, 55)
}
#[test]
fn union_07_55() {
    union(7, 55)
}
#[test]
fn delta_07_56() {
    delta(7, 56)
}
#[test]
fn union_07_56() {
    union(7, 56)
}
#[test]
fn delta_07_57() {
    delta(7, 57)
}
#[test]
fn union_07_57() {
    union(7, 57)
}
#[test]
fn delta_07_58() {
    delta(7, 58)
}
#[test]
fn union_07_58() {
    union(7, 58)
}
#[test]
fn delta_07_59() {
    delta(7, 59)
}
#[test]
fn union_07_59() {
    union(7, 59)
}
#[test]
fn delta_07_60() {
    delta(7, 60)
}
#[test]
fn union_07_60() {
    union(7, 60)
}
#[test]
fn delta_07_61() {
    delta(7, 61)
}
#[test]
fn union_07_61() {
    union(7, 61)
}
#[test]
fn delta_07_62() {
    delta(7, 62)
}
#[test]
fn union_07_62() {
    union(7, 62)
}
#[test]
fn delta_07_63() {
    delta(7, 63)
}
#[test]
fn union_07_63() {
    union(7, 63)
}
#[test]
fn delta_08_00() {
    delta(8, 0)
}
#[test]
fn union_08_00() {
    union(8, 0)
}
#[test]
fn delta_08_01() {
    delta(8, 1)
}
#[test]
fn union_08_01() {
    union(8, 1)
}
#[test]
fn delta_08_02() {
    delta(8, 2)
}
#[test]
fn union_08_02() {
    union(8, 2)
}
#[test]
fn delta_08_03() {
    delta(8, 3)
}
#[test]
fn union_08_03() {
    union(8, 3)
}
#[test]
fn delta_08_04() {
    delta(8, 4)
}
#[test]
fn union_08_04() {
    union(8, 4)
}
#[test]
fn delta_08_05() {
    delta(8, 5)
}
#[test]
fn union_08_05() {
    union(8, 5)
}
#[test]
fn delta_08_06() {
    delta(8, 6)
}
#[test]
fn union_08_06() {
    union(8, 6)
}
#[test]
fn delta_08_07() {
    delta(8, 7)
}
#[test]
fn union_08_07() {
    union(8, 7)
}
#[test]
fn delta_08_08() {
    delta(8, 8)
}
#[test]
fn union_08_08() {
    union(8, 8)
}
#[test]
fn delta_08_09() {
    delta(8, 9)
}
#[test]
fn union_08_09() {
    union(8, 9)
}
#[test]
fn delta_08_10() {
    delta(8, 10)
}
#[test]
fn union_08_10() {
    union(8, 10)
}
#[test]
fn delta_08_11() {
    delta(8, 11)
}
#[test]
fn union_08_11() {
    union(8, 11)
}
#[test]
fn delta_08_12() {
    delta(8, 12)
}
#[test]
fn union_08_12() {
    union(8, 12)
}
#[test]
fn delta_08_13() {
    delta(8, 13)
}
#[test]
fn union_08_13() {
    union(8, 13)
}
#[test]
fn delta_08_14() {
    delta(8, 14)
}
#[test]
fn union_08_14() {
    union(8, 14)
}
#[test]
fn delta_08_15() {
    delta(8, 15)
}
#[test]
fn union_08_15() {
    union(8, 15)
}
#[test]
fn delta_08_16() {
    delta(8, 16)
}
#[test]
fn union_08_16() {
    union(8, 16)
}
#[test]
fn delta_08_17() {
    delta(8, 17)
}
#[test]
fn union_08_17() {
    union(8, 17)
}
#[test]
fn delta_08_18() {
    delta(8, 18)
}
#[test]
fn union_08_18() {
    union(8, 18)
}
#[test]
fn delta_08_19() {
    delta(8, 19)
}
#[test]
fn union_08_19() {
    union(8, 19)
}
#[test]
fn delta_08_20() {
    delta(8, 20)
}
#[test]
fn union_08_20() {
    union(8, 20)
}
#[test]
fn delta_08_21() {
    delta(8, 21)
}
#[test]
fn union_08_21() {
    union(8, 21)
}
#[test]
fn delta_08_22() {
    delta(8, 22)
}
#[test]
fn union_08_22() {
    union(8, 22)
}
#[test]
fn delta_08_23() {
    delta(8, 23)
}
#[test]
fn union_08_23() {
    union(8, 23)
}
#[test]
fn delta_08_24() {
    delta(8, 24)
}
#[test]
fn union_08_24() {
    union(8, 24)
}
#[test]
fn delta_08_25() {
    delta(8, 25)
}
#[test]
fn union_08_25() {
    union(8, 25)
}
#[test]
fn delta_08_26() {
    delta(8, 26)
}
#[test]
fn union_08_26() {
    union(8, 26)
}
#[test]
fn delta_08_27() {
    delta(8, 27)
}
#[test]
fn union_08_27() {
    union(8, 27)
}
#[test]
fn delta_08_28() {
    delta(8, 28)
}
#[test]
fn union_08_28() {
    union(8, 28)
}
#[test]
fn delta_08_29() {
    delta(8, 29)
}
#[test]
fn union_08_29() {
    union(8, 29)
}
#[test]
fn delta_08_30() {
    delta(8, 30)
}
#[test]
fn union_08_30() {
    union(8, 30)
}
#[test]
fn delta_08_31() {
    delta(8, 31)
}
#[test]
fn union_08_31() {
    union(8, 31)
}
#[test]
fn delta_08_32() {
    delta(8, 32)
}
#[test]
fn union_08_32() {
    union(8, 32)
}
#[test]
fn delta_08_33() {
    delta(8, 33)
}
#[test]
fn union_08_33() {
    union(8, 33)
}
#[test]
fn delta_08_34() {
    delta(8, 34)
}
#[test]
fn union_08_34() {
    union(8, 34)
}
#[test]
fn delta_08_35() {
    delta(8, 35)
}
#[test]
fn union_08_35() {
    union(8, 35)
}
#[test]
fn delta_08_36() {
    delta(8, 36)
}
#[test]
fn union_08_36() {
    union(8, 36)
}
#[test]
fn delta_08_37() {
    delta(8, 37)
}
#[test]
fn union_08_37() {
    union(8, 37)
}
#[test]
fn delta_08_38() {
    delta(8, 38)
}
#[test]
fn union_08_38() {
    union(8, 38)
}
#[test]
fn delta_08_39() {
    delta(8, 39)
}
#[test]
fn union_08_39() {
    union(8, 39)
}
#[test]
fn delta_08_40() {
    delta(8, 40)
}
#[test]
fn union_08_40() {
    union(8, 40)
}
#[test]
fn delta_08_41() {
    delta(8, 41)
}
#[test]
fn union_08_41() {
    union(8, 41)
}
#[test]
fn delta_08_42() {
    delta(8, 42)
}
#[test]
fn union_08_42() {
    union(8, 42)
}
#[test]
fn delta_08_43() {
    delta(8, 43)
}
#[test]
fn union_08_43() {
    union(8, 43)
}
#[test]
fn delta_08_44() {
    delta(8, 44)
}
#[test]
fn union_08_44() {
    union(8, 44)
}
#[test]
fn delta_08_45() {
    delta(8, 45)
}
#[test]
fn union_08_45() {
    union(8, 45)
}
#[test]
fn delta_08_46() {
    delta(8, 46)
}
#[test]
fn union_08_46() {
    union(8, 46)
}
#[test]
fn delta_08_47() {
    delta(8, 47)
}
#[test]
fn union_08_47() {
    union(8, 47)
}
#[test]
fn delta_08_48() {
    delta(8, 48)
}
#[test]
fn union_08_48() {
    union(8, 48)
}
#[test]
fn delta_08_49() {
    delta(8, 49)
}
#[test]
fn union_08_49() {
    union(8, 49)
}
#[test]
fn delta_08_50() {
    delta(8, 50)
}
#[test]
fn union_08_50() {
    union(8, 50)
}
#[test]
fn delta_08_51() {
    delta(8, 51)
}
#[test]
fn union_08_51() {
    union(8, 51)
}
#[test]
fn delta_08_52() {
    delta(8, 52)
}
#[test]
fn union_08_52() {
    union(8, 52)
}
#[test]
fn delta_08_53() {
    delta(8, 53)
}
#[test]
fn union_08_53() {
    union(8, 53)
}
#[test]
fn delta_08_54() {
    delta(8, 54)
}
#[test]
fn union_08_54() {
    union(8, 54)
}
#[test]
fn delta_08_55() {
    delta(8, 55)
}
#[test]
fn union_08_55() {
    union(8, 55)
}
#[test]
fn delta_08_56() {
    delta(8, 56)
}
#[test]
fn union_08_56() {
    union(8, 56)
}
#[test]
fn delta_08_57() {
    delta(8, 57)
}
#[test]
fn union_08_57() {
    union(8, 57)
}
#[test]
fn delta_08_58() {
    delta(8, 58)
}
#[test]
fn union_08_58() {
    union(8, 58)
}
#[test]
fn delta_08_59() {
    delta(8, 59)
}
#[test]
fn union_08_59() {
    union(8, 59)
}
#[test]
fn delta_08_60() {
    delta(8, 60)
}
#[test]
fn union_08_60() {
    union(8, 60)
}
#[test]
fn delta_08_61() {
    delta(8, 61)
}
#[test]
fn union_08_61() {
    union(8, 61)
}
#[test]
fn delta_08_62() {
    delta(8, 62)
}
#[test]
fn union_08_62() {
    union(8, 62)
}
#[test]
fn delta_08_63() {
    delta(8, 63)
}
#[test]
fn union_08_63() {
    union(8, 63)
}
#[test]
fn delta_09_00() {
    delta(9, 0)
}
#[test]
fn union_09_00() {
    union(9, 0)
}
#[test]
fn delta_09_01() {
    delta(9, 1)
}
#[test]
fn union_09_01() {
    union(9, 1)
}
#[test]
fn delta_09_02() {
    delta(9, 2)
}
#[test]
fn union_09_02() {
    union(9, 2)
}
#[test]
fn delta_09_03() {
    delta(9, 3)
}
#[test]
fn union_09_03() {
    union(9, 3)
}
#[test]
fn delta_09_04() {
    delta(9, 4)
}
#[test]
fn union_09_04() {
    union(9, 4)
}
#[test]
fn delta_09_05() {
    delta(9, 5)
}
#[test]
fn union_09_05() {
    union(9, 5)
}
#[test]
fn delta_09_06() {
    delta(9, 6)
}
#[test]
fn union_09_06() {
    union(9, 6)
}
#[test]
fn delta_09_07() {
    delta(9, 7)
}
#[test]
fn union_09_07() {
    union(9, 7)
}
#[test]
fn delta_09_08() {
    delta(9, 8)
}
#[test]
fn union_09_08() {
    union(9, 8)
}
#[test]
fn delta_09_09() {
    delta(9, 9)
}
#[test]
fn union_09_09() {
    union(9, 9)
}
#[test]
fn delta_09_10() {
    delta(9, 10)
}
#[test]
fn union_09_10() {
    union(9, 10)
}
#[test]
fn delta_09_11() {
    delta(9, 11)
}
#[test]
fn union_09_11() {
    union(9, 11)
}
#[test]
fn delta_09_12() {
    delta(9, 12)
}
#[test]
fn union_09_12() {
    union(9, 12)
}
#[test]
fn delta_09_13() {
    delta(9, 13)
}
#[test]
fn union_09_13() {
    union(9, 13)
}
#[test]
fn delta_09_14() {
    delta(9, 14)
}
#[test]
fn union_09_14() {
    union(9, 14)
}
#[test]
fn delta_09_15() {
    delta(9, 15)
}
#[test]
fn union_09_15() {
    union(9, 15)
}
#[test]
fn delta_09_16() {
    delta(9, 16)
}
#[test]
fn union_09_16() {
    union(9, 16)
}
#[test]
fn delta_09_17() {
    delta(9, 17)
}
#[test]
fn union_09_17() {
    union(9, 17)
}
#[test]
fn delta_09_18() {
    delta(9, 18)
}
#[test]
fn union_09_18() {
    union(9, 18)
}
#[test]
fn delta_09_19() {
    delta(9, 19)
}
#[test]
fn union_09_19() {
    union(9, 19)
}
#[test]
fn delta_09_20() {
    delta(9, 20)
}
#[test]
fn union_09_20() {
    union(9, 20)
}
#[test]
fn delta_09_21() {
    delta(9, 21)
}
#[test]
fn union_09_21() {
    union(9, 21)
}
#[test]
fn delta_09_22() {
    delta(9, 22)
}
#[test]
fn union_09_22() {
    union(9, 22)
}
#[test]
fn delta_09_23() {
    delta(9, 23)
}
#[test]
fn union_09_23() {
    union(9, 23)
}
#[test]
fn delta_09_24() {
    delta(9, 24)
}
#[test]
fn union_09_24() {
    union(9, 24)
}
#[test]
fn delta_09_25() {
    delta(9, 25)
}
#[test]
fn union_09_25() {
    union(9, 25)
}
#[test]
fn delta_09_26() {
    delta(9, 26)
}
#[test]
fn union_09_26() {
    union(9, 26)
}
#[test]
fn delta_09_27() {
    delta(9, 27)
}
#[test]
fn union_09_27() {
    union(9, 27)
}
#[test]
fn delta_09_28() {
    delta(9, 28)
}
#[test]
fn union_09_28() {
    union(9, 28)
}
#[test]
fn delta_09_29() {
    delta(9, 29)
}
#[test]
fn union_09_29() {
    union(9, 29)
}
#[test]
fn delta_09_30() {
    delta(9, 30)
}
#[test]
fn union_09_30() {
    union(9, 30)
}
#[test]
fn delta_09_31() {
    delta(9, 31)
}
#[test]
fn union_09_31() {
    union(9, 31)
}
#[test]
fn delta_09_32() {
    delta(9, 32)
}
#[test]
fn union_09_32() {
    union(9, 32)
}
#[test]
fn delta_09_33() {
    delta(9, 33)
}
#[test]
fn union_09_33() {
    union(9, 33)
}
#[test]
fn delta_09_34() {
    delta(9, 34)
}
#[test]
fn union_09_34() {
    union(9, 34)
}
#[test]
fn delta_09_35() {
    delta(9, 35)
}
#[test]
fn union_09_35() {
    union(9, 35)
}
#[test]
fn delta_09_36() {
    delta(9, 36)
}
#[test]
fn union_09_36() {
    union(9, 36)
}
#[test]
fn delta_09_37() {
    delta(9, 37)
}
#[test]
fn union_09_37() {
    union(9, 37)
}
#[test]
fn delta_09_38() {
    delta(9, 38)
}
#[test]
fn union_09_38() {
    union(9, 38)
}
#[test]
fn delta_09_39() {
    delta(9, 39)
}
#[test]
fn union_09_39() {
    union(9, 39)
}
#[test]
fn delta_09_40() {
    delta(9, 40)
}
#[test]
fn union_09_40() {
    union(9, 40)
}
#[test]
fn delta_09_41() {
    delta(9, 41)
}
#[test]
fn union_09_41() {
    union(9, 41)
}
#[test]
fn delta_09_42() {
    delta(9, 42)
}
#[test]
fn union_09_42() {
    union(9, 42)
}
#[test]
fn delta_09_43() {
    delta(9, 43)
}
#[test]
fn union_09_43() {
    union(9, 43)
}
#[test]
fn delta_09_44() {
    delta(9, 44)
}
#[test]
fn union_09_44() {
    union(9, 44)
}
#[test]
fn delta_09_45() {
    delta(9, 45)
}
#[test]
fn union_09_45() {
    union(9, 45)
}
#[test]
fn delta_09_46() {
    delta(9, 46)
}
#[test]
fn union_09_46() {
    union(9, 46)
}
#[test]
fn delta_09_47() {
    delta(9, 47)
}
#[test]
fn union_09_47() {
    union(9, 47)
}
#[test]
fn delta_09_48() {
    delta(9, 48)
}
#[test]
fn union_09_48() {
    union(9, 48)
}
#[test]
fn delta_09_49() {
    delta(9, 49)
}
#[test]
fn union_09_49() {
    union(9, 49)
}
#[test]
fn delta_09_50() {
    delta(9, 50)
}
#[test]
fn union_09_50() {
    union(9, 50)
}
#[test]
fn delta_09_51() {
    delta(9, 51)
}
#[test]
fn union_09_51() {
    union(9, 51)
}
#[test]
fn delta_09_52() {
    delta(9, 52)
}
#[test]
fn union_09_52() {
    union(9, 52)
}
#[test]
fn delta_09_53() {
    delta(9, 53)
}
#[test]
fn union_09_53() {
    union(9, 53)
}
#[test]
fn delta_09_54() {
    delta(9, 54)
}
#[test]
fn union_09_54() {
    union(9, 54)
}
#[test]
fn delta_09_55() {
    delta(9, 55)
}
#[test]
fn union_09_55() {
    union(9, 55)
}
#[test]
fn delta_09_56() {
    delta(9, 56)
}
#[test]
fn union_09_56() {
    union(9, 56)
}
#[test]
fn delta_09_57() {
    delta(9, 57)
}
#[test]
fn union_09_57() {
    union(9, 57)
}
#[test]
fn delta_09_58() {
    delta(9, 58)
}
#[test]
fn union_09_58() {
    union(9, 58)
}
#[test]
fn delta_09_59() {
    delta(9, 59)
}
#[test]
fn union_09_59() {
    union(9, 59)
}
#[test]
fn delta_09_60() {
    delta(9, 60)
}
#[test]
fn union_09_60() {
    union(9, 60)
}
#[test]
fn delta_09_61() {
    delta(9, 61)
}
#[test]
fn union_09_61() {
    union(9, 61)
}
#[test]
fn delta_09_62() {
    delta(9, 62)
}
#[test]
fn union_09_62() {
    union(9, 62)
}
#[test]
fn delta_09_63() {
    delta(9, 63)
}
#[test]
fn union_09_63() {
    union(9, 63)
}
#[test]
fn delta_10_00() {
    delta(10, 0)
}
#[test]
fn union_10_00() {
    union(10, 0)
}
#[test]
fn delta_10_01() {
    delta(10, 1)
}
#[test]
fn union_10_01() {
    union(10, 1)
}
#[test]
fn delta_10_02() {
    delta(10, 2)
}
#[test]
fn union_10_02() {
    union(10, 2)
}
#[test]
fn delta_10_03() {
    delta(10, 3)
}
#[test]
fn union_10_03() {
    union(10, 3)
}
#[test]
fn delta_10_04() {
    delta(10, 4)
}
#[test]
fn union_10_04() {
    union(10, 4)
}
#[test]
fn delta_10_05() {
    delta(10, 5)
}
#[test]
fn union_10_05() {
    union(10, 5)
}
#[test]
fn delta_10_06() {
    delta(10, 6)
}
#[test]
fn union_10_06() {
    union(10, 6)
}
#[test]
fn delta_10_07() {
    delta(10, 7)
}
#[test]
fn union_10_07() {
    union(10, 7)
}
#[test]
fn delta_10_08() {
    delta(10, 8)
}
#[test]
fn union_10_08() {
    union(10, 8)
}
#[test]
fn delta_10_09() {
    delta(10, 9)
}
#[test]
fn union_10_09() {
    union(10, 9)
}
#[test]
fn delta_10_10() {
    delta(10, 10)
}
#[test]
fn union_10_10() {
    union(10, 10)
}
#[test]
fn delta_10_11() {
    delta(10, 11)
}
#[test]
fn union_10_11() {
    union(10, 11)
}
#[test]
fn delta_10_12() {
    delta(10, 12)
}
#[test]
fn union_10_12() {
    union(10, 12)
}
#[test]
fn delta_10_13() {
    delta(10, 13)
}
#[test]
fn union_10_13() {
    union(10, 13)
}
#[test]
fn delta_10_14() {
    delta(10, 14)
}
#[test]
fn union_10_14() {
    union(10, 14)
}
#[test]
fn delta_10_15() {
    delta(10, 15)
}
#[test]
fn union_10_15() {
    union(10, 15)
}
#[test]
fn delta_10_16() {
    delta(10, 16)
}
#[test]
fn union_10_16() {
    union(10, 16)
}
#[test]
fn delta_10_17() {
    delta(10, 17)
}
#[test]
fn union_10_17() {
    union(10, 17)
}
#[test]
fn delta_10_18() {
    delta(10, 18)
}
#[test]
fn union_10_18() {
    union(10, 18)
}
#[test]
fn delta_10_19() {
    delta(10, 19)
}
#[test]
fn union_10_19() {
    union(10, 19)
}
#[test]
fn delta_10_20() {
    delta(10, 20)
}
#[test]
fn union_10_20() {
    union(10, 20)
}
#[test]
fn delta_10_21() {
    delta(10, 21)
}
#[test]
fn union_10_21() {
    union(10, 21)
}
#[test]
fn delta_10_22() {
    delta(10, 22)
}
#[test]
fn union_10_22() {
    union(10, 22)
}
#[test]
fn delta_10_23() {
    delta(10, 23)
}
#[test]
fn union_10_23() {
    union(10, 23)
}
#[test]
fn delta_10_24() {
    delta(10, 24)
}
#[test]
fn union_10_24() {
    union(10, 24)
}
#[test]
fn delta_10_25() {
    delta(10, 25)
}
#[test]
fn union_10_25() {
    union(10, 25)
}
#[test]
fn delta_10_26() {
    delta(10, 26)
}
#[test]
fn union_10_26() {
    union(10, 26)
}
#[test]
fn delta_10_27() {
    delta(10, 27)
}
#[test]
fn union_10_27() {
    union(10, 27)
}
#[test]
fn delta_10_28() {
    delta(10, 28)
}
#[test]
fn union_10_28() {
    union(10, 28)
}
#[test]
fn delta_10_29() {
    delta(10, 29)
}
#[test]
fn union_10_29() {
    union(10, 29)
}
#[test]
fn delta_10_30() {
    delta(10, 30)
}
#[test]
fn union_10_30() {
    union(10, 30)
}
#[test]
fn delta_10_31() {
    delta(10, 31)
}
#[test]
fn union_10_31() {
    union(10, 31)
}
#[test]
fn delta_10_32() {
    delta(10, 32)
}
#[test]
fn union_10_32() {
    union(10, 32)
}
#[test]
fn delta_10_33() {
    delta(10, 33)
}
#[test]
fn union_10_33() {
    union(10, 33)
}
#[test]
fn delta_10_34() {
    delta(10, 34)
}
#[test]
fn union_10_34() {
    union(10, 34)
}
#[test]
fn delta_10_35() {
    delta(10, 35)
}
#[test]
fn union_10_35() {
    union(10, 35)
}
#[test]
fn delta_10_36() {
    delta(10, 36)
}
#[test]
fn union_10_36() {
    union(10, 36)
}
#[test]
fn delta_10_37() {
    delta(10, 37)
}
#[test]
fn union_10_37() {
    union(10, 37)
}
#[test]
fn delta_10_38() {
    delta(10, 38)
}
#[test]
fn union_10_38() {
    union(10, 38)
}
#[test]
fn delta_10_39() {
    delta(10, 39)
}
#[test]
fn union_10_39() {
    union(10, 39)
}
#[test]
fn delta_10_40() {
    delta(10, 40)
}
#[test]
fn union_10_40() {
    union(10, 40)
}
#[test]
fn delta_10_41() {
    delta(10, 41)
}
#[test]
fn union_10_41() {
    union(10, 41)
}
#[test]
fn delta_10_42() {
    delta(10, 42)
}
#[test]
fn union_10_42() {
    union(10, 42)
}
#[test]
fn delta_10_43() {
    delta(10, 43)
}
#[test]
fn union_10_43() {
    union(10, 43)
}
#[test]
fn delta_10_44() {
    delta(10, 44)
}
#[test]
fn union_10_44() {
    union(10, 44)
}
#[test]
fn delta_10_45() {
    delta(10, 45)
}
#[test]
fn union_10_45() {
    union(10, 45)
}
#[test]
fn delta_10_46() {
    delta(10, 46)
}
#[test]
fn union_10_46() {
    union(10, 46)
}
#[test]
fn delta_10_47() {
    delta(10, 47)
}
#[test]
fn union_10_47() {
    union(10, 47)
}
#[test]
fn delta_10_48() {
    delta(10, 48)
}
#[test]
fn union_10_48() {
    union(10, 48)
}
#[test]
fn delta_10_49() {
    delta(10, 49)
}
#[test]
fn union_10_49() {
    union(10, 49)
}
#[test]
fn delta_10_50() {
    delta(10, 50)
}
#[test]
fn union_10_50() {
    union(10, 50)
}
#[test]
fn delta_10_51() {
    delta(10, 51)
}
#[test]
fn union_10_51() {
    union(10, 51)
}
#[test]
fn delta_10_52() {
    delta(10, 52)
}
#[test]
fn union_10_52() {
    union(10, 52)
}
#[test]
fn delta_10_53() {
    delta(10, 53)
}
#[test]
fn union_10_53() {
    union(10, 53)
}
#[test]
fn delta_10_54() {
    delta(10, 54)
}
#[test]
fn union_10_54() {
    union(10, 54)
}
#[test]
fn delta_10_55() {
    delta(10, 55)
}
#[test]
fn union_10_55() {
    union(10, 55)
}
#[test]
fn delta_10_56() {
    delta(10, 56)
}
#[test]
fn union_10_56() {
    union(10, 56)
}
#[test]
fn delta_10_57() {
    delta(10, 57)
}
#[test]
fn union_10_57() {
    union(10, 57)
}
#[test]
fn delta_10_58() {
    delta(10, 58)
}
#[test]
fn union_10_58() {
    union(10, 58)
}
#[test]
fn delta_10_59() {
    delta(10, 59)
}
#[test]
fn union_10_59() {
    union(10, 59)
}
#[test]
fn delta_10_60() {
    delta(10, 60)
}
#[test]
fn union_10_60() {
    union(10, 60)
}
#[test]
fn delta_10_61() {
    delta(10, 61)
}
#[test]
fn union_10_61() {
    union(10, 61)
}
#[test]
fn delta_10_62() {
    delta(10, 62)
}
#[test]
fn union_10_62() {
    union(10, 62)
}
#[test]
fn delta_10_63() {
    delta(10, 63)
}
#[test]
fn union_10_63() {
    union(10, 63)
}
#[test]
fn delta_11_00() {
    delta(11, 0)
}
#[test]
fn union_11_00() {
    union(11, 0)
}
#[test]
fn delta_11_01() {
    delta(11, 1)
}
#[test]
fn union_11_01() {
    union(11, 1)
}
#[test]
fn delta_11_02() {
    delta(11, 2)
}
#[test]
fn union_11_02() {
    union(11, 2)
}
#[test]
fn delta_11_03() {
    delta(11, 3)
}
#[test]
fn union_11_03() {
    union(11, 3)
}
#[test]
fn delta_11_04() {
    delta(11, 4)
}
#[test]
fn union_11_04() {
    union(11, 4)
}
#[test]
fn delta_11_05() {
    delta(11, 5)
}
#[test]
fn union_11_05() {
    union(11, 5)
}
#[test]
fn delta_11_06() {
    delta(11, 6)
}
#[test]
fn union_11_06() {
    union(11, 6)
}
#[test]
fn delta_11_07() {
    delta(11, 7)
}
#[test]
fn union_11_07() {
    union(11, 7)
}
#[test]
fn delta_11_08() {
    delta(11, 8)
}
#[test]
fn union_11_08() {
    union(11, 8)
}
#[test]
fn delta_11_09() {
    delta(11, 9)
}
#[test]
fn union_11_09() {
    union(11, 9)
}
#[test]
fn delta_11_10() {
    delta(11, 10)
}
#[test]
fn union_11_10() {
    union(11, 10)
}
#[test]
fn delta_11_11() {
    delta(11, 11)
}
#[test]
fn union_11_11() {
    union(11, 11)
}
#[test]
fn delta_11_12() {
    delta(11, 12)
}
#[test]
fn union_11_12() {
    union(11, 12)
}
#[test]
fn delta_11_13() {
    delta(11, 13)
}
#[test]
fn union_11_13() {
    union(11, 13)
}
#[test]
fn delta_11_14() {
    delta(11, 14)
}
#[test]
fn union_11_14() {
    union(11, 14)
}
#[test]
fn delta_11_15() {
    delta(11, 15)
}
#[test]
fn union_11_15() {
    union(11, 15)
}
#[test]
fn delta_11_16() {
    delta(11, 16)
}
#[test]
fn union_11_16() {
    union(11, 16)
}
#[test]
fn delta_11_17() {
    delta(11, 17)
}
#[test]
fn union_11_17() {
    union(11, 17)
}
#[test]
fn delta_11_18() {
    delta(11, 18)
}
#[test]
fn union_11_18() {
    union(11, 18)
}
#[test]
fn delta_11_19() {
    delta(11, 19)
}
#[test]
fn union_11_19() {
    union(11, 19)
}
#[test]
fn delta_11_20() {
    delta(11, 20)
}
#[test]
fn union_11_20() {
    union(11, 20)
}
#[test]
fn delta_11_21() {
    delta(11, 21)
}
#[test]
fn union_11_21() {
    union(11, 21)
}
#[test]
fn delta_11_22() {
    delta(11, 22)
}
#[test]
fn union_11_22() {
    union(11, 22)
}
#[test]
fn delta_11_23() {
    delta(11, 23)
}
#[test]
fn union_11_23() {
    union(11, 23)
}
#[test]
fn delta_11_24() {
    delta(11, 24)
}
#[test]
fn union_11_24() {
    union(11, 24)
}
#[test]
fn delta_11_25() {
    delta(11, 25)
}
#[test]
fn union_11_25() {
    union(11, 25)
}
#[test]
fn delta_11_26() {
    delta(11, 26)
}
#[test]
fn union_11_26() {
    union(11, 26)
}
#[test]
fn delta_11_27() {
    delta(11, 27)
}
#[test]
fn union_11_27() {
    union(11, 27)
}
#[test]
fn delta_11_28() {
    delta(11, 28)
}
#[test]
fn union_11_28() {
    union(11, 28)
}
#[test]
fn delta_11_29() {
    delta(11, 29)
}
#[test]
fn union_11_29() {
    union(11, 29)
}
#[test]
fn delta_11_30() {
    delta(11, 30)
}
#[test]
fn union_11_30() {
    union(11, 30)
}
#[test]
fn delta_11_31() {
    delta(11, 31)
}
#[test]
fn union_11_31() {
    union(11, 31)
}
#[test]
fn delta_11_32() {
    delta(11, 32)
}
#[test]
fn union_11_32() {
    union(11, 32)
}
#[test]
fn delta_11_33() {
    delta(11, 33)
}
#[test]
fn union_11_33() {
    union(11, 33)
}
#[test]
fn delta_11_34() {
    delta(11, 34)
}
#[test]
fn union_11_34() {
    union(11, 34)
}
#[test]
fn delta_11_35() {
    delta(11, 35)
}
#[test]
fn union_11_35() {
    union(11, 35)
}
#[test]
fn delta_11_36() {
    delta(11, 36)
}
#[test]
fn union_11_36() {
    union(11, 36)
}
#[test]
fn delta_11_37() {
    delta(11, 37)
}
#[test]
fn union_11_37() {
    union(11, 37)
}
#[test]
fn delta_11_38() {
    delta(11, 38)
}
#[test]
fn union_11_38() {
    union(11, 38)
}
#[test]
fn delta_11_39() {
    delta(11, 39)
}
#[test]
fn union_11_39() {
    union(11, 39)
}
#[test]
fn delta_11_40() {
    delta(11, 40)
}
#[test]
fn union_11_40() {
    union(11, 40)
}
#[test]
fn delta_11_41() {
    delta(11, 41)
}
#[test]
fn union_11_41() {
    union(11, 41)
}
#[test]
fn delta_11_42() {
    delta(11, 42)
}
#[test]
fn union_11_42() {
    union(11, 42)
}
#[test]
fn delta_11_43() {
    delta(11, 43)
}
#[test]
fn union_11_43() {
    union(11, 43)
}
#[test]
fn delta_11_44() {
    delta(11, 44)
}
#[test]
fn union_11_44() {
    union(11, 44)
}
#[test]
fn delta_11_45() {
    delta(11, 45)
}
#[test]
fn union_11_45() {
    union(11, 45)
}
#[test]
fn delta_11_46() {
    delta(11, 46)
}
#[test]
fn union_11_46() {
    union(11, 46)
}
#[test]
fn delta_11_47() {
    delta(11, 47)
}
#[test]
fn union_11_47() {
    union(11, 47)
}
#[test]
fn delta_11_48() {
    delta(11, 48)
}
#[test]
fn union_11_48() {
    union(11, 48)
}
#[test]
fn delta_11_49() {
    delta(11, 49)
}
#[test]
fn union_11_49() {
    union(11, 49)
}
#[test]
fn delta_11_50() {
    delta(11, 50)
}
#[test]
fn union_11_50() {
    union(11, 50)
}
#[test]
fn delta_11_51() {
    delta(11, 51)
}
#[test]
fn union_11_51() {
    union(11, 51)
}
#[test]
fn delta_11_52() {
    delta(11, 52)
}
#[test]
fn union_11_52() {
    union(11, 52)
}
#[test]
fn delta_11_53() {
    delta(11, 53)
}
#[test]
fn union_11_53() {
    union(11, 53)
}
#[test]
fn delta_11_54() {
    delta(11, 54)
}
#[test]
fn union_11_54() {
    union(11, 54)
}
#[test]
fn delta_11_55() {
    delta(11, 55)
}
#[test]
fn union_11_55() {
    union(11, 55)
}
#[test]
fn delta_11_56() {
    delta(11, 56)
}
#[test]
fn union_11_56() {
    union(11, 56)
}
#[test]
fn delta_11_57() {
    delta(11, 57)
}
#[test]
fn union_11_57() {
    union(11, 57)
}
#[test]
fn delta_11_58() {
    delta(11, 58)
}
#[test]
fn union_11_58() {
    union(11, 58)
}
#[test]
fn delta_11_59() {
    delta(11, 59)
}
#[test]
fn union_11_59() {
    union(11, 59)
}
#[test]
fn delta_11_60() {
    delta(11, 60)
}
#[test]
fn union_11_60() {
    union(11, 60)
}
#[test]
fn delta_11_61() {
    delta(11, 61)
}
#[test]
fn union_11_61() {
    union(11, 61)
}
#[test]
fn delta_11_62() {
    delta(11, 62)
}
#[test]
fn union_11_62() {
    union(11, 62)
}
#[test]
fn delta_11_63() {
    delta(11, 63)
}
#[test]
fn union_11_63() {
    union(11, 63)
}
#[test]
fn delta_12_00() {
    delta(12, 0)
}
#[test]
fn union_12_00() {
    union(12, 0)
}
#[test]
fn delta_12_01() {
    delta(12, 1)
}
#[test]
fn union_12_01() {
    union(12, 1)
}
#[test]
fn delta_12_02() {
    delta(12, 2)
}
#[test]
fn union_12_02() {
    union(12, 2)
}
#[test]
fn delta_12_03() {
    delta(12, 3)
}
#[test]
fn union_12_03() {
    union(12, 3)
}
#[test]
fn delta_12_04() {
    delta(12, 4)
}
#[test]
fn union_12_04() {
    union(12, 4)
}
#[test]
fn delta_12_05() {
    delta(12, 5)
}
#[test]
fn union_12_05() {
    union(12, 5)
}
#[test]
fn delta_12_06() {
    delta(12, 6)
}
#[test]
fn union_12_06() {
    union(12, 6)
}
#[test]
fn delta_12_07() {
    delta(12, 7)
}
#[test]
fn union_12_07() {
    union(12, 7)
}
#[test]
fn delta_12_08() {
    delta(12, 8)
}
#[test]
fn union_12_08() {
    union(12, 8)
}
#[test]
fn delta_12_09() {
    delta(12, 9)
}
#[test]
fn union_12_09() {
    union(12, 9)
}
#[test]
fn delta_12_10() {
    delta(12, 10)
}
#[test]
fn union_12_10() {
    union(12, 10)
}
#[test]
fn delta_12_11() {
    delta(12, 11)
}
#[test]
fn union_12_11() {
    union(12, 11)
}
#[test]
fn delta_12_12() {
    delta(12, 12)
}
#[test]
fn union_12_12() {
    union(12, 12)
}
#[test]
fn delta_12_13() {
    delta(12, 13)
}
#[test]
fn union_12_13() {
    union(12, 13)
}
#[test]
fn delta_12_14() {
    delta(12, 14)
}
#[test]
fn union_12_14() {
    union(12, 14)
}
#[test]
fn delta_12_15() {
    delta(12, 15)
}
#[test]
fn union_12_15() {
    union(12, 15)
}
#[test]
fn delta_12_16() {
    delta(12, 16)
}
#[test]
fn union_12_16() {
    union(12, 16)
}
#[test]
fn delta_12_17() {
    delta(12, 17)
}
#[test]
fn union_12_17() {
    union(12, 17)
}
#[test]
fn delta_12_18() {
    delta(12, 18)
}
#[test]
fn union_12_18() {
    union(12, 18)
}
#[test]
fn delta_12_19() {
    delta(12, 19)
}
#[test]
fn union_12_19() {
    union(12, 19)
}
#[test]
fn delta_12_20() {
    delta(12, 20)
}
#[test]
fn union_12_20() {
    union(12, 20)
}
#[test]
fn delta_12_21() {
    delta(12, 21)
}
#[test]
fn union_12_21() {
    union(12, 21)
}
#[test]
fn delta_12_22() {
    delta(12, 22)
}
#[test]
fn union_12_22() {
    union(12, 22)
}
#[test]
fn delta_12_23() {
    delta(12, 23)
}
#[test]
fn union_12_23() {
    union(12, 23)
}
#[test]
fn delta_12_24() {
    delta(12, 24)
}
#[test]
fn union_12_24() {
    union(12, 24)
}
#[test]
fn delta_12_25() {
    delta(12, 25)
}
#[test]
fn union_12_25() {
    union(12, 25)
}
#[test]
fn delta_12_26() {
    delta(12, 26)
}
#[test]
fn union_12_26() {
    union(12, 26)
}
#[test]
fn delta_12_27() {
    delta(12, 27)
}
#[test]
fn union_12_27() {
    union(12, 27)
}
#[test]
fn delta_12_28() {
    delta(12, 28)
}
#[test]
fn union_12_28() {
    union(12, 28)
}
#[test]
fn delta_12_29() {
    delta(12, 29)
}
#[test]
fn union_12_29() {
    union(12, 29)
}
#[test]
fn delta_12_30() {
    delta(12, 30)
}
#[test]
fn union_12_30() {
    union(12, 30)
}
#[test]
fn delta_12_31() {
    delta(12, 31)
}
#[test]
fn union_12_31() {
    union(12, 31)
}
#[test]
fn delta_12_32() {
    delta(12, 32)
}
#[test]
fn union_12_32() {
    union(12, 32)
}
#[test]
fn delta_12_33() {
    delta(12, 33)
}
#[test]
fn union_12_33() {
    union(12, 33)
}
#[test]
fn delta_12_34() {
    delta(12, 34)
}
#[test]
fn union_12_34() {
    union(12, 34)
}
#[test]
fn delta_12_35() {
    delta(12, 35)
}
#[test]
fn union_12_35() {
    union(12, 35)
}
#[test]
fn delta_12_36() {
    delta(12, 36)
}
#[test]
fn union_12_36() {
    union(12, 36)
}
#[test]
fn delta_12_37() {
    delta(12, 37)
}
#[test]
fn union_12_37() {
    union(12, 37)
}
#[test]
fn delta_12_38() {
    delta(12, 38)
}
#[test]
fn union_12_38() {
    union(12, 38)
}
#[test]
fn delta_12_39() {
    delta(12, 39)
}
#[test]
fn union_12_39() {
    union(12, 39)
}
#[test]
fn delta_12_40() {
    delta(12, 40)
}
#[test]
fn union_12_40() {
    union(12, 40)
}
#[test]
fn delta_12_41() {
    delta(12, 41)
}
#[test]
fn union_12_41() {
    union(12, 41)
}
#[test]
fn delta_12_42() {
    delta(12, 42)
}
#[test]
fn union_12_42() {
    union(12, 42)
}
#[test]
fn delta_12_43() {
    delta(12, 43)
}
#[test]
fn union_12_43() {
    union(12, 43)
}
#[test]
fn delta_12_44() {
    delta(12, 44)
}
#[test]
fn union_12_44() {
    union(12, 44)
}
#[test]
fn delta_12_45() {
    delta(12, 45)
}
#[test]
fn union_12_45() {
    union(12, 45)
}
#[test]
fn delta_12_46() {
    delta(12, 46)
}
#[test]
fn union_12_46() {
    union(12, 46)
}
#[test]
fn delta_12_47() {
    delta(12, 47)
}
#[test]
fn union_12_47() {
    union(12, 47)
}
#[test]
fn delta_12_48() {
    delta(12, 48)
}
#[test]
fn union_12_48() {
    union(12, 48)
}
#[test]
fn delta_12_49() {
    delta(12, 49)
}
#[test]
fn union_12_49() {
    union(12, 49)
}
#[test]
fn delta_12_50() {
    delta(12, 50)
}
#[test]
fn union_12_50() {
    union(12, 50)
}
#[test]
fn delta_12_51() {
    delta(12, 51)
}
#[test]
fn union_12_51() {
    union(12, 51)
}
#[test]
fn delta_12_52() {
    delta(12, 52)
}
#[test]
fn union_12_52() {
    union(12, 52)
}
#[test]
fn delta_12_53() {
    delta(12, 53)
}
#[test]
fn union_12_53() {
    union(12, 53)
}
#[test]
fn delta_12_54() {
    delta(12, 54)
}
#[test]
fn union_12_54() {
    union(12, 54)
}
#[test]
fn delta_12_55() {
    delta(12, 55)
}
#[test]
fn union_12_55() {
    union(12, 55)
}
#[test]
fn delta_12_56() {
    delta(12, 56)
}
#[test]
fn union_12_56() {
    union(12, 56)
}
#[test]
fn delta_12_57() {
    delta(12, 57)
}
#[test]
fn union_12_57() {
    union(12, 57)
}
#[test]
fn delta_12_58() {
    delta(12, 58)
}
#[test]
fn union_12_58() {
    union(12, 58)
}
#[test]
fn delta_12_59() {
    delta(12, 59)
}
#[test]
fn union_12_59() {
    union(12, 59)
}
#[test]
fn delta_12_60() {
    delta(12, 60)
}
#[test]
fn union_12_60() {
    union(12, 60)
}
#[test]
fn delta_12_61() {
    delta(12, 61)
}
#[test]
fn union_12_61() {
    union(12, 61)
}
#[test]
fn delta_12_62() {
    delta(12, 62)
}
#[test]
fn union_12_62() {
    union(12, 62)
}
#[test]
fn delta_12_63() {
    delta(12, 63)
}
#[test]
fn union_12_63() {
    union(12, 63)
}
#[test]
fn delta_13_00() {
    delta(13, 0)
}
#[test]
fn union_13_00() {
    union(13, 0)
}
#[test]
fn delta_13_01() {
    delta(13, 1)
}
#[test]
fn union_13_01() {
    union(13, 1)
}
#[test]
fn delta_13_02() {
    delta(13, 2)
}
#[test]
fn union_13_02() {
    union(13, 2)
}
#[test]
fn delta_13_03() {
    delta(13, 3)
}
#[test]
fn union_13_03() {
    union(13, 3)
}
#[test]
fn delta_13_04() {
    delta(13, 4)
}
#[test]
fn union_13_04() {
    union(13, 4)
}
#[test]
fn delta_13_05() {
    delta(13, 5)
}
#[test]
fn union_13_05() {
    union(13, 5)
}
#[test]
fn delta_13_06() {
    delta(13, 6)
}
#[test]
fn union_13_06() {
    union(13, 6)
}
#[test]
fn delta_13_07() {
    delta(13, 7)
}
#[test]
fn union_13_07() {
    union(13, 7)
}
#[test]
fn delta_13_08() {
    delta(13, 8)
}
#[test]
fn union_13_08() {
    union(13, 8)
}
#[test]
fn delta_13_09() {
    delta(13, 9)
}
#[test]
fn union_13_09() {
    union(13, 9)
}
#[test]
fn delta_13_10() {
    delta(13, 10)
}
#[test]
fn union_13_10() {
    union(13, 10)
}
#[test]
fn delta_13_11() {
    delta(13, 11)
}
#[test]
fn union_13_11() {
    union(13, 11)
}
#[test]
fn delta_13_12() {
    delta(13, 12)
}
#[test]
fn union_13_12() {
    union(13, 12)
}
#[test]
fn delta_13_13() {
    delta(13, 13)
}
#[test]
fn union_13_13() {
    union(13, 13)
}
#[test]
fn delta_13_14() {
    delta(13, 14)
}
#[test]
fn union_13_14() {
    union(13, 14)
}
#[test]
fn delta_13_15() {
    delta(13, 15)
}
#[test]
fn union_13_15() {
    union(13, 15)
}
#[test]
fn delta_13_16() {
    delta(13, 16)
}
#[test]
fn union_13_16() {
    union(13, 16)
}
#[test]
fn delta_13_17() {
    delta(13, 17)
}
#[test]
fn union_13_17() {
    union(13, 17)
}
#[test]
fn delta_13_18() {
    delta(13, 18)
}
#[test]
fn union_13_18() {
    union(13, 18)
}
#[test]
fn delta_13_19() {
    delta(13, 19)
}
#[test]
fn union_13_19() {
    union(13, 19)
}
#[test]
fn delta_13_20() {
    delta(13, 20)
}
#[test]
fn union_13_20() {
    union(13, 20)
}
#[test]
fn delta_13_21() {
    delta(13, 21)
}
#[test]
fn union_13_21() {
    union(13, 21)
}
#[test]
fn delta_13_22() {
    delta(13, 22)
}
#[test]
fn union_13_22() {
    union(13, 22)
}
#[test]
fn delta_13_23() {
    delta(13, 23)
}
#[test]
fn union_13_23() {
    union(13, 23)
}
#[test]
fn delta_13_24() {
    delta(13, 24)
}
#[test]
fn union_13_24() {
    union(13, 24)
}
#[test]
fn delta_13_25() {
    delta(13, 25)
}
#[test]
fn union_13_25() {
    union(13, 25)
}
#[test]
fn delta_13_26() {
    delta(13, 26)
}
#[test]
fn union_13_26() {
    union(13, 26)
}
#[test]
fn delta_13_27() {
    delta(13, 27)
}
#[test]
fn union_13_27() {
    union(13, 27)
}
#[test]
fn delta_13_28() {
    delta(13, 28)
}
#[test]
fn union_13_28() {
    union(13, 28)
}
#[test]
fn delta_13_29() {
    delta(13, 29)
}
#[test]
fn union_13_29() {
    union(13, 29)
}
#[test]
fn delta_13_30() {
    delta(13, 30)
}
#[test]
fn union_13_30() {
    union(13, 30)
}
#[test]
fn delta_13_31() {
    delta(13, 31)
}
#[test]
fn union_13_31() {
    union(13, 31)
}
#[test]
fn delta_13_32() {
    delta(13, 32)
}
#[test]
fn union_13_32() {
    union(13, 32)
}
#[test]
fn delta_13_33() {
    delta(13, 33)
}
#[test]
fn union_13_33() {
    union(13, 33)
}
#[test]
fn delta_13_34() {
    delta(13, 34)
}
#[test]
fn union_13_34() {
    union(13, 34)
}
#[test]
fn delta_13_35() {
    delta(13, 35)
}
#[test]
fn union_13_35() {
    union(13, 35)
}
#[test]
fn delta_13_36() {
    delta(13, 36)
}
#[test]
fn union_13_36() {
    union(13, 36)
}
#[test]
fn delta_13_37() {
    delta(13, 37)
}
#[test]
fn union_13_37() {
    union(13, 37)
}
#[test]
fn delta_13_38() {
    delta(13, 38)
}
#[test]
fn union_13_38() {
    union(13, 38)
}
#[test]
fn delta_13_39() {
    delta(13, 39)
}
#[test]
fn union_13_39() {
    union(13, 39)
}
#[test]
fn delta_13_40() {
    delta(13, 40)
}
#[test]
fn union_13_40() {
    union(13, 40)
}
#[test]
fn delta_13_41() {
    delta(13, 41)
}
#[test]
fn union_13_41() {
    union(13, 41)
}
#[test]
fn delta_13_42() {
    delta(13, 42)
}
#[test]
fn union_13_42() {
    union(13, 42)
}
#[test]
fn delta_13_43() {
    delta(13, 43)
}
#[test]
fn union_13_43() {
    union(13, 43)
}
#[test]
fn delta_13_44() {
    delta(13, 44)
}
#[test]
fn union_13_44() {
    union(13, 44)
}
#[test]
fn delta_13_45() {
    delta(13, 45)
}
#[test]
fn union_13_45() {
    union(13, 45)
}
#[test]
fn delta_13_46() {
    delta(13, 46)
}
#[test]
fn union_13_46() {
    union(13, 46)
}
#[test]
fn delta_13_47() {
    delta(13, 47)
}
#[test]
fn union_13_47() {
    union(13, 47)
}
#[test]
fn delta_13_48() {
    delta(13, 48)
}
#[test]
fn union_13_48() {
    union(13, 48)
}
#[test]
fn delta_13_49() {
    delta(13, 49)
}
#[test]
fn union_13_49() {
    union(13, 49)
}
#[test]
fn delta_13_50() {
    delta(13, 50)
}
#[test]
fn union_13_50() {
    union(13, 50)
}
#[test]
fn delta_13_51() {
    delta(13, 51)
}
#[test]
fn union_13_51() {
    union(13, 51)
}
#[test]
fn delta_13_52() {
    delta(13, 52)
}
#[test]
fn union_13_52() {
    union(13, 52)
}
#[test]
fn delta_13_53() {
    delta(13, 53)
}
#[test]
fn union_13_53() {
    union(13, 53)
}
#[test]
fn delta_13_54() {
    delta(13, 54)
}
#[test]
fn union_13_54() {
    union(13, 54)
}
#[test]
fn delta_13_55() {
    delta(13, 55)
}
#[test]
fn union_13_55() {
    union(13, 55)
}
#[test]
fn delta_13_56() {
    delta(13, 56)
}
#[test]
fn union_13_56() {
    union(13, 56)
}
#[test]
fn delta_13_57() {
    delta(13, 57)
}
#[test]
fn union_13_57() {
    union(13, 57)
}
#[test]
fn delta_13_58() {
    delta(13, 58)
}
#[test]
fn union_13_58() {
    union(13, 58)
}
#[test]
fn delta_13_59() {
    delta(13, 59)
}
#[test]
fn union_13_59() {
    union(13, 59)
}
#[test]
fn delta_13_60() {
    delta(13, 60)
}
#[test]
fn union_13_60() {
    union(13, 60)
}
#[test]
fn delta_13_61() {
    delta(13, 61)
}
#[test]
fn union_13_61() {
    union(13, 61)
}
#[test]
fn delta_13_62() {
    delta(13, 62)
}
#[test]
fn union_13_62() {
    union(13, 62)
}
#[test]
fn delta_13_63() {
    delta(13, 63)
}
#[test]
fn union_13_63() {
    union(13, 63)
}
#[test]
fn delta_14_00() {
    delta(14, 0)
}
#[test]
fn union_14_00() {
    union(14, 0)
}
#[test]
fn delta_14_01() {
    delta(14, 1)
}
#[test]
fn union_14_01() {
    union(14, 1)
}
#[test]
fn delta_14_02() {
    delta(14, 2)
}
#[test]
fn union_14_02() {
    union(14, 2)
}
#[test]
fn delta_14_03() {
    delta(14, 3)
}
#[test]
fn union_14_03() {
    union(14, 3)
}
#[test]
fn delta_14_04() {
    delta(14, 4)
}
#[test]
fn union_14_04() {
    union(14, 4)
}
#[test]
fn delta_14_05() {
    delta(14, 5)
}
#[test]
fn union_14_05() {
    union(14, 5)
}
#[test]
fn delta_14_06() {
    delta(14, 6)
}
#[test]
fn union_14_06() {
    union(14, 6)
}
#[test]
fn delta_14_07() {
    delta(14, 7)
}
#[test]
fn union_14_07() {
    union(14, 7)
}
#[test]
fn delta_14_08() {
    delta(14, 8)
}
#[test]
fn union_14_08() {
    union(14, 8)
}
#[test]
fn delta_14_09() {
    delta(14, 9)
}
#[test]
fn union_14_09() {
    union(14, 9)
}
#[test]
fn delta_14_10() {
    delta(14, 10)
}
#[test]
fn union_14_10() {
    union(14, 10)
}
#[test]
fn delta_14_11() {
    delta(14, 11)
}
#[test]
fn union_14_11() {
    union(14, 11)
}
#[test]
fn delta_14_12() {
    delta(14, 12)
}
#[test]
fn union_14_12() {
    union(14, 12)
}
#[test]
fn delta_14_13() {
    delta(14, 13)
}
#[test]
fn union_14_13() {
    union(14, 13)
}
#[test]
fn delta_14_14() {
    delta(14, 14)
}
#[test]
fn union_14_14() {
    union(14, 14)
}
#[test]
fn delta_14_15() {
    delta(14, 15)
}
#[test]
fn union_14_15() {
    union(14, 15)
}
#[test]
fn delta_14_16() {
    delta(14, 16)
}
#[test]
fn union_14_16() {
    union(14, 16)
}
#[test]
fn delta_14_17() {
    delta(14, 17)
}
#[test]
fn union_14_17() {
    union(14, 17)
}
#[test]
fn delta_14_18() {
    delta(14, 18)
}
#[test]
fn union_14_18() {
    union(14, 18)
}
#[test]
fn delta_14_19() {
    delta(14, 19)
}
#[test]
fn union_14_19() {
    union(14, 19)
}
#[test]
fn delta_14_20() {
    delta(14, 20)
}
#[test]
fn union_14_20() {
    union(14, 20)
}
#[test]
fn delta_14_21() {
    delta(14, 21)
}
#[test]
fn union_14_21() {
    union(14, 21)
}
#[test]
fn delta_14_22() {
    delta(14, 22)
}
#[test]
fn union_14_22() {
    union(14, 22)
}
#[test]
fn delta_14_23() {
    delta(14, 23)
}
#[test]
fn union_14_23() {
    union(14, 23)
}
#[test]
fn delta_14_24() {
    delta(14, 24)
}
#[test]
fn union_14_24() {
    union(14, 24)
}
#[test]
fn delta_14_25() {
    delta(14, 25)
}
#[test]
fn union_14_25() {
    union(14, 25)
}
#[test]
fn delta_14_26() {
    delta(14, 26)
}
#[test]
fn union_14_26() {
    union(14, 26)
}
#[test]
fn delta_14_27() {
    delta(14, 27)
}
#[test]
fn union_14_27() {
    union(14, 27)
}
#[test]
fn delta_14_28() {
    delta(14, 28)
}
#[test]
fn union_14_28() {
    union(14, 28)
}
#[test]
fn delta_14_29() {
    delta(14, 29)
}
#[test]
fn union_14_29() {
    union(14, 29)
}
#[test]
fn delta_14_30() {
    delta(14, 30)
}
#[test]
fn union_14_30() {
    union(14, 30)
}
#[test]
fn delta_14_31() {
    delta(14, 31)
}
#[test]
fn union_14_31() {
    union(14, 31)
}
#[test]
fn delta_14_32() {
    delta(14, 32)
}
#[test]
fn union_14_32() {
    union(14, 32)
}
#[test]
fn delta_14_33() {
    delta(14, 33)
}
#[test]
fn union_14_33() {
    union(14, 33)
}
#[test]
fn delta_14_34() {
    delta(14, 34)
}
#[test]
fn union_14_34() {
    union(14, 34)
}
#[test]
fn delta_14_35() {
    delta(14, 35)
}
#[test]
fn union_14_35() {
    union(14, 35)
}
#[test]
fn delta_14_36() {
    delta(14, 36)
}
#[test]
fn union_14_36() {
    union(14, 36)
}
#[test]
fn delta_14_37() {
    delta(14, 37)
}
#[test]
fn union_14_37() {
    union(14, 37)
}
#[test]
fn delta_14_38() {
    delta(14, 38)
}
#[test]
fn union_14_38() {
    union(14, 38)
}
#[test]
fn delta_14_39() {
    delta(14, 39)
}
#[test]
fn union_14_39() {
    union(14, 39)
}
#[test]
fn delta_14_40() {
    delta(14, 40)
}
#[test]
fn union_14_40() {
    union(14, 40)
}
#[test]
fn delta_14_41() {
    delta(14, 41)
}
#[test]
fn union_14_41() {
    union(14, 41)
}
#[test]
fn delta_14_42() {
    delta(14, 42)
}
#[test]
fn union_14_42() {
    union(14, 42)
}
#[test]
fn delta_14_43() {
    delta(14, 43)
}
#[test]
fn union_14_43() {
    union(14, 43)
}
#[test]
fn delta_14_44() {
    delta(14, 44)
}
#[test]
fn union_14_44() {
    union(14, 44)
}
#[test]
fn delta_14_45() {
    delta(14, 45)
}
#[test]
fn union_14_45() {
    union(14, 45)
}
#[test]
fn delta_14_46() {
    delta(14, 46)
}
#[test]
fn union_14_46() {
    union(14, 46)
}
#[test]
fn delta_14_47() {
    delta(14, 47)
}
#[test]
fn union_14_47() {
    union(14, 47)
}
#[test]
fn delta_14_48() {
    delta(14, 48)
}
#[test]
fn union_14_48() {
    union(14, 48)
}
#[test]
fn delta_14_49() {
    delta(14, 49)
}
#[test]
fn union_14_49() {
    union(14, 49)
}
#[test]
fn delta_14_50() {
    delta(14, 50)
}
#[test]
fn union_14_50() {
    union(14, 50)
}
#[test]
fn delta_14_51() {
    delta(14, 51)
}
#[test]
fn union_14_51() {
    union(14, 51)
}
#[test]
fn delta_14_52() {
    delta(14, 52)
}
#[test]
fn union_14_52() {
    union(14, 52)
}
#[test]
fn delta_14_53() {
    delta(14, 53)
}
#[test]
fn union_14_53() {
    union(14, 53)
}
#[test]
fn delta_14_54() {
    delta(14, 54)
}
#[test]
fn union_14_54() {
    union(14, 54)
}
#[test]
fn delta_14_55() {
    delta(14, 55)
}
#[test]
fn union_14_55() {
    union(14, 55)
}
#[test]
fn delta_14_56() {
    delta(14, 56)
}
#[test]
fn union_14_56() {
    union(14, 56)
}
#[test]
fn delta_14_57() {
    delta(14, 57)
}
#[test]
fn union_14_57() {
    union(14, 57)
}
#[test]
fn delta_14_58() {
    delta(14, 58)
}
#[test]
fn union_14_58() {
    union(14, 58)
}
#[test]
fn delta_14_59() {
    delta(14, 59)
}
#[test]
fn union_14_59() {
    union(14, 59)
}
#[test]
fn delta_14_60() {
    delta(14, 60)
}
#[test]
fn union_14_60() {
    union(14, 60)
}
#[test]
fn delta_14_61() {
    delta(14, 61)
}
#[test]
fn union_14_61() {
    union(14, 61)
}
#[test]
fn delta_14_62() {
    delta(14, 62)
}
#[test]
fn union_14_62() {
    union(14, 62)
}
#[test]
fn delta_14_63() {
    delta(14, 63)
}
#[test]
fn union_14_63() {
    union(14, 63)
}
#[test]
fn delta_15_00() {
    delta(15, 0)
}
#[test]
fn union_15_00() {
    union(15, 0)
}
#[test]
fn delta_15_01() {
    delta(15, 1)
}
#[test]
fn union_15_01() {
    union(15, 1)
}
#[test]
fn delta_15_02() {
    delta(15, 2)
}
#[test]
fn union_15_02() {
    union(15, 2)
}
#[test]
fn delta_15_03() {
    delta(15, 3)
}
#[test]
fn union_15_03() {
    union(15, 3)
}
#[test]
fn delta_15_04() {
    delta(15, 4)
}
#[test]
fn union_15_04() {
    union(15, 4)
}
#[test]
fn delta_15_05() {
    delta(15, 5)
}
#[test]
fn union_15_05() {
    union(15, 5)
}
#[test]
fn delta_15_06() {
    delta(15, 6)
}
#[test]
fn union_15_06() {
    union(15, 6)
}
#[test]
fn delta_15_07() {
    delta(15, 7)
}
#[test]
fn union_15_07() {
    union(15, 7)
}
#[test]
fn delta_15_08() {
    delta(15, 8)
}
#[test]
fn union_15_08() {
    union(15, 8)
}
#[test]
fn delta_15_09() {
    delta(15, 9)
}
#[test]
fn union_15_09() {
    union(15, 9)
}
#[test]
fn delta_15_10() {
    delta(15, 10)
}
#[test]
fn union_15_10() {
    union(15, 10)
}
#[test]
fn delta_15_11() {
    delta(15, 11)
}
#[test]
fn union_15_11() {
    union(15, 11)
}
#[test]
fn delta_15_12() {
    delta(15, 12)
}
#[test]
fn union_15_12() {
    union(15, 12)
}
#[test]
fn delta_15_13() {
    delta(15, 13)
}
#[test]
fn union_15_13() {
    union(15, 13)
}
#[test]
fn delta_15_14() {
    delta(15, 14)
}
#[test]
fn union_15_14() {
    union(15, 14)
}
#[test]
fn delta_15_15() {
    delta(15, 15)
}
#[test]
fn union_15_15() {
    union(15, 15)
}
#[test]
fn delta_15_16() {
    delta(15, 16)
}
#[test]
fn union_15_16() {
    union(15, 16)
}
#[test]
fn delta_15_17() {
    delta(15, 17)
}
#[test]
fn union_15_17() {
    union(15, 17)
}
#[test]
fn delta_15_18() {
    delta(15, 18)
}
#[test]
fn union_15_18() {
    union(15, 18)
}
#[test]
fn delta_15_19() {
    delta(15, 19)
}
#[test]
fn union_15_19() {
    union(15, 19)
}
#[test]
fn delta_15_20() {
    delta(15, 20)
}
#[test]
fn union_15_20() {
    union(15, 20)
}
#[test]
fn delta_15_21() {
    delta(15, 21)
}
#[test]
fn union_15_21() {
    union(15, 21)
}
#[test]
fn delta_15_22() {
    delta(15, 22)
}
#[test]
fn union_15_22() {
    union(15, 22)
}
#[test]
fn delta_15_23() {
    delta(15, 23)
}
#[test]
fn union_15_23() {
    union(15, 23)
}
#[test]
fn delta_15_24() {
    delta(15, 24)
}
#[test]
fn union_15_24() {
    union(15, 24)
}
#[test]
fn delta_15_25() {
    delta(15, 25)
}
#[test]
fn union_15_25() {
    union(15, 25)
}
#[test]
fn delta_15_26() {
    delta(15, 26)
}
#[test]
fn union_15_26() {
    union(15, 26)
}
#[test]
fn delta_15_27() {
    delta(15, 27)
}
#[test]
fn union_15_27() {
    union(15, 27)
}
#[test]
fn delta_15_28() {
    delta(15, 28)
}
#[test]
fn union_15_28() {
    union(15, 28)
}
#[test]
fn delta_15_29() {
    delta(15, 29)
}
#[test]
fn union_15_29() {
    union(15, 29)
}
#[test]
fn delta_15_30() {
    delta(15, 30)
}
#[test]
fn union_15_30() {
    union(15, 30)
}
#[test]
fn delta_15_31() {
    delta(15, 31)
}
#[test]
fn union_15_31() {
    union(15, 31)
}
#[test]
fn delta_15_32() {
    delta(15, 32)
}
#[test]
fn union_15_32() {
    union(15, 32)
}
#[test]
fn delta_15_33() {
    delta(15, 33)
}
#[test]
fn union_15_33() {
    union(15, 33)
}
#[test]
fn delta_15_34() {
    delta(15, 34)
}
#[test]
fn union_15_34() {
    union(15, 34)
}
#[test]
fn delta_15_35() {
    delta(15, 35)
}
#[test]
fn union_15_35() {
    union(15, 35)
}
#[test]
fn delta_15_36() {
    delta(15, 36)
}
#[test]
fn union_15_36() {
    union(15, 36)
}
#[test]
fn delta_15_37() {
    delta(15, 37)
}
#[test]
fn union_15_37() {
    union(15, 37)
}
#[test]
fn delta_15_38() {
    delta(15, 38)
}
#[test]
fn union_15_38() {
    union(15, 38)
}
#[test]
fn delta_15_39() {
    delta(15, 39)
}
#[test]
fn union_15_39() {
    union(15, 39)
}
#[test]
fn delta_15_40() {
    delta(15, 40)
}
#[test]
fn union_15_40() {
    union(15, 40)
}
#[test]
fn delta_15_41() {
    delta(15, 41)
}
#[test]
fn union_15_41() {
    union(15, 41)
}
#[test]
fn delta_15_42() {
    delta(15, 42)
}
#[test]
fn union_15_42() {
    union(15, 42)
}
#[test]
fn delta_15_43() {
    delta(15, 43)
}
#[test]
fn union_15_43() {
    union(15, 43)
}
#[test]
fn delta_15_44() {
    delta(15, 44)
}
#[test]
fn union_15_44() {
    union(15, 44)
}
#[test]
fn delta_15_45() {
    delta(15, 45)
}
#[test]
fn union_15_45() {
    union(15, 45)
}
#[test]
fn delta_15_46() {
    delta(15, 46)
}
#[test]
fn union_15_46() {
    union(15, 46)
}
#[test]
fn delta_15_47() {
    delta(15, 47)
}
#[test]
fn union_15_47() {
    union(15, 47)
}
#[test]
fn delta_15_48() {
    delta(15, 48)
}
#[test]
fn union_15_48() {
    union(15, 48)
}
#[test]
fn delta_15_49() {
    delta(15, 49)
}
#[test]
fn union_15_49() {
    union(15, 49)
}
#[test]
fn delta_15_50() {
    delta(15, 50)
}
#[test]
fn union_15_50() {
    union(15, 50)
}
#[test]
fn delta_15_51() {
    delta(15, 51)
}
#[test]
fn union_15_51() {
    union(15, 51)
}
#[test]
fn delta_15_52() {
    delta(15, 52)
}
#[test]
fn union_15_52() {
    union(15, 52)
}
#[test]
fn delta_15_53() {
    delta(15, 53)
}
#[test]
fn union_15_53() {
    union(15, 53)
}
#[test]
fn delta_15_54() {
    delta(15, 54)
}
#[test]
fn union_15_54() {
    union(15, 54)
}
#[test]
fn delta_15_55() {
    delta(15, 55)
}
#[test]
fn union_15_55() {
    union(15, 55)
}
#[test]
fn delta_15_56() {
    delta(15, 56)
}
#[test]
fn union_15_56() {
    union(15, 56)
}
#[test]
fn delta_15_57() {
    delta(15, 57)
}
#[test]
fn union_15_57() {
    union(15, 57)
}
#[test]
fn delta_15_58() {
    delta(15, 58)
}
#[test]
fn union_15_58() {
    union(15, 58)
}
#[test]
fn delta_15_59() {
    delta(15, 59)
}
#[test]
fn union_15_59() {
    union(15, 59)
}
#[test]
fn delta_15_60() {
    delta(15, 60)
}
#[test]
fn union_15_60() {
    union(15, 60)
}
#[test]
fn delta_15_61() {
    delta(15, 61)
}
#[test]
fn union_15_61() {
    union(15, 61)
}
#[test]
fn delta_15_62() {
    delta(15, 62)
}
#[test]
fn union_15_62() {
    union(15, 62)
}
#[test]
fn delta_15_63() {
    delta(15, 63)
}
#[test]
fn union_15_63() {
    union(15, 63)
}
#[test]
fn delta_16_00() {
    delta(16, 0)
}
#[test]
fn union_16_00() {
    union(16, 0)
}
#[test]
fn delta_16_01() {
    delta(16, 1)
}
#[test]
fn union_16_01() {
    union(16, 1)
}
#[test]
fn delta_16_02() {
    delta(16, 2)
}
#[test]
fn union_16_02() {
    union(16, 2)
}
#[test]
fn delta_16_03() {
    delta(16, 3)
}
#[test]
fn union_16_03() {
    union(16, 3)
}
#[test]
fn delta_16_04() {
    delta(16, 4)
}
#[test]
fn union_16_04() {
    union(16, 4)
}
#[test]
fn delta_16_05() {
    delta(16, 5)
}
#[test]
fn union_16_05() {
    union(16, 5)
}
#[test]
fn delta_16_06() {
    delta(16, 6)
}
#[test]
fn union_16_06() {
    union(16, 6)
}
#[test]
fn delta_16_07() {
    delta(16, 7)
}
#[test]
fn union_16_07() {
    union(16, 7)
}
#[test]
fn delta_16_08() {
    delta(16, 8)
}
#[test]
fn union_16_08() {
    union(16, 8)
}
#[test]
fn delta_16_09() {
    delta(16, 9)
}
#[test]
fn union_16_09() {
    union(16, 9)
}
#[test]
fn delta_16_10() {
    delta(16, 10)
}
#[test]
fn union_16_10() {
    union(16, 10)
}
#[test]
fn delta_16_11() {
    delta(16, 11)
}
#[test]
fn union_16_11() {
    union(16, 11)
}
#[test]
fn delta_16_12() {
    delta(16, 12)
}
#[test]
fn union_16_12() {
    union(16, 12)
}
#[test]
fn delta_16_13() {
    delta(16, 13)
}
#[test]
fn union_16_13() {
    union(16, 13)
}
#[test]
fn delta_16_14() {
    delta(16, 14)
}
#[test]
fn union_16_14() {
    union(16, 14)
}
#[test]
fn delta_16_15() {
    delta(16, 15)
}
#[test]
fn union_16_15() {
    union(16, 15)
}
#[test]
fn delta_16_16() {
    delta(16, 16)
}
#[test]
fn union_16_16() {
    union(16, 16)
}
#[test]
fn delta_16_17() {
    delta(16, 17)
}
#[test]
fn union_16_17() {
    union(16, 17)
}
#[test]
fn delta_16_18() {
    delta(16, 18)
}
#[test]
fn union_16_18() {
    union(16, 18)
}
#[test]
fn delta_16_19() {
    delta(16, 19)
}
#[test]
fn union_16_19() {
    union(16, 19)
}
#[test]
fn delta_16_20() {
    delta(16, 20)
}
#[test]
fn union_16_20() {
    union(16, 20)
}
#[test]
fn delta_16_21() {
    delta(16, 21)
}
#[test]
fn union_16_21() {
    union(16, 21)
}
#[test]
fn delta_16_22() {
    delta(16, 22)
}
#[test]
fn union_16_22() {
    union(16, 22)
}
#[test]
fn delta_16_23() {
    delta(16, 23)
}
#[test]
fn union_16_23() {
    union(16, 23)
}
#[test]
fn delta_16_24() {
    delta(16, 24)
}
#[test]
fn union_16_24() {
    union(16, 24)
}
#[test]
fn delta_16_25() {
    delta(16, 25)
}
#[test]
fn union_16_25() {
    union(16, 25)
}
#[test]
fn delta_16_26() {
    delta(16, 26)
}
#[test]
fn union_16_26() {
    union(16, 26)
}
#[test]
fn delta_16_27() {
    delta(16, 27)
}
#[test]
fn union_16_27() {
    union(16, 27)
}
#[test]
fn delta_16_28() {
    delta(16, 28)
}
#[test]
fn union_16_28() {
    union(16, 28)
}
#[test]
fn delta_16_29() {
    delta(16, 29)
}
#[test]
fn union_16_29() {
    union(16, 29)
}
#[test]
fn delta_16_30() {
    delta(16, 30)
}
#[test]
fn union_16_30() {
    union(16, 30)
}
#[test]
fn delta_16_31() {
    delta(16, 31)
}
#[test]
fn union_16_31() {
    union(16, 31)
}
#[test]
fn delta_16_32() {
    delta(16, 32)
}
#[test]
fn union_16_32() {
    union(16, 32)
}
#[test]
fn delta_16_33() {
    delta(16, 33)
}
#[test]
fn union_16_33() {
    union(16, 33)
}
#[test]
fn delta_16_34() {
    delta(16, 34)
}
#[test]
fn union_16_34() {
    union(16, 34)
}
#[test]
fn delta_16_35() {
    delta(16, 35)
}
#[test]
fn union_16_35() {
    union(16, 35)
}
#[test]
fn delta_16_36() {
    delta(16, 36)
}
#[test]
fn union_16_36() {
    union(16, 36)
}
#[test]
fn delta_16_37() {
    delta(16, 37)
}
#[test]
fn union_16_37() {
    union(16, 37)
}
#[test]
fn delta_16_38() {
    delta(16, 38)
}
#[test]
fn union_16_38() {
    union(16, 38)
}
#[test]
fn delta_16_39() {
    delta(16, 39)
}
#[test]
fn union_16_39() {
    union(16, 39)
}
#[test]
fn delta_16_40() {
    delta(16, 40)
}
#[test]
fn union_16_40() {
    union(16, 40)
}
#[test]
fn delta_16_41() {
    delta(16, 41)
}
#[test]
fn union_16_41() {
    union(16, 41)
}
#[test]
fn delta_16_42() {
    delta(16, 42)
}
#[test]
fn union_16_42() {
    union(16, 42)
}
#[test]
fn delta_16_43() {
    delta(16, 43)
}
#[test]
fn union_16_43() {
    union(16, 43)
}
#[test]
fn delta_16_44() {
    delta(16, 44)
}
#[test]
fn union_16_44() {
    union(16, 44)
}
#[test]
fn delta_16_45() {
    delta(16, 45)
}
#[test]
fn union_16_45() {
    union(16, 45)
}
#[test]
fn delta_16_46() {
    delta(16, 46)
}
#[test]
fn union_16_46() {
    union(16, 46)
}
#[test]
fn delta_16_47() {
    delta(16, 47)
}
#[test]
fn union_16_47() {
    union(16, 47)
}
#[test]
fn delta_16_48() {
    delta(16, 48)
}
#[test]
fn union_16_48() {
    union(16, 48)
}
#[test]
fn delta_16_49() {
    delta(16, 49)
}
#[test]
fn union_16_49() {
    union(16, 49)
}
#[test]
fn delta_16_50() {
    delta(16, 50)
}
#[test]
fn union_16_50() {
    union(16, 50)
}
#[test]
fn delta_16_51() {
    delta(16, 51)
}
#[test]
fn union_16_51() {
    union(16, 51)
}
#[test]
fn delta_16_52() {
    delta(16, 52)
}
#[test]
fn union_16_52() {
    union(16, 52)
}
#[test]
fn delta_16_53() {
    delta(16, 53)
}
#[test]
fn union_16_53() {
    union(16, 53)
}
#[test]
fn delta_16_54() {
    delta(16, 54)
}
#[test]
fn union_16_54() {
    union(16, 54)
}
#[test]
fn delta_16_55() {
    delta(16, 55)
}
#[test]
fn union_16_55() {
    union(16, 55)
}
#[test]
fn delta_16_56() {
    delta(16, 56)
}
#[test]
fn union_16_56() {
    union(16, 56)
}
#[test]
fn delta_16_57() {
    delta(16, 57)
}
#[test]
fn union_16_57() {
    union(16, 57)
}
#[test]
fn delta_16_58() {
    delta(16, 58)
}
#[test]
fn union_16_58() {
    union(16, 58)
}
#[test]
fn delta_16_59() {
    delta(16, 59)
}
#[test]
fn union_16_59() {
    union(16, 59)
}
#[test]
fn delta_16_60() {
    delta(16, 60)
}
#[test]
fn union_16_60() {
    union(16, 60)
}
#[test]
fn delta_16_61() {
    delta(16, 61)
}
#[test]
fn union_16_61() {
    union(16, 61)
}
#[test]
fn delta_16_62() {
    delta(16, 62)
}
#[test]
fn union_16_62() {
    union(16, 62)
}
#[test]
fn delta_16_63() {
    delta(16, 63)
}
#[test]
fn union_16_63() {
    union(16, 63)
}
#[test]
fn delta_17_00() {
    delta(17, 0)
}
#[test]
fn union_17_00() {
    union(17, 0)
}
#[test]
fn delta_17_01() {
    delta(17, 1)
}
#[test]
fn union_17_01() {
    union(17, 1)
}
#[test]
fn delta_17_02() {
    delta(17, 2)
}
#[test]
fn union_17_02() {
    union(17, 2)
}
#[test]
fn delta_17_03() {
    delta(17, 3)
}
#[test]
fn union_17_03() {
    union(17, 3)
}
#[test]
fn delta_17_04() {
    delta(17, 4)
}
#[test]
fn union_17_04() {
    union(17, 4)
}
#[test]
fn delta_17_05() {
    delta(17, 5)
}
#[test]
fn union_17_05() {
    union(17, 5)
}
#[test]
fn delta_17_06() {
    delta(17, 6)
}
#[test]
fn union_17_06() {
    union(17, 6)
}
#[test]
fn delta_17_07() {
    delta(17, 7)
}
#[test]
fn union_17_07() {
    union(17, 7)
}
#[test]
fn delta_17_08() {
    delta(17, 8)
}
#[test]
fn union_17_08() {
    union(17, 8)
}
#[test]
fn delta_17_09() {
    delta(17, 9)
}
#[test]
fn union_17_09() {
    union(17, 9)
}
#[test]
fn delta_17_10() {
    delta(17, 10)
}
#[test]
fn union_17_10() {
    union(17, 10)
}
#[test]
fn delta_17_11() {
    delta(17, 11)
}
#[test]
fn union_17_11() {
    union(17, 11)
}
#[test]
fn delta_17_12() {
    delta(17, 12)
}
#[test]
fn union_17_12() {
    union(17, 12)
}
#[test]
fn delta_17_13() {
    delta(17, 13)
}
#[test]
fn union_17_13() {
    union(17, 13)
}
#[test]
fn delta_17_14() {
    delta(17, 14)
}
#[test]
fn union_17_14() {
    union(17, 14)
}
#[test]
fn delta_17_15() {
    delta(17, 15)
}
#[test]
fn union_17_15() {
    union(17, 15)
}
#[test]
fn delta_17_16() {
    delta(17, 16)
}
#[test]
fn union_17_16() {
    union(17, 16)
}
#[test]
fn delta_17_17() {
    delta(17, 17)
}
#[test]
fn union_17_17() {
    union(17, 17)
}
#[test]
fn delta_17_18() {
    delta(17, 18)
}
#[test]
fn union_17_18() {
    union(17, 18)
}
#[test]
fn delta_17_19() {
    delta(17, 19)
}
#[test]
fn union_17_19() {
    union(17, 19)
}
#[test]
fn delta_17_20() {
    delta(17, 20)
}
#[test]
fn union_17_20() {
    union(17, 20)
}
#[test]
fn delta_17_21() {
    delta(17, 21)
}
#[test]
fn union_17_21() {
    union(17, 21)
}
#[test]
fn delta_17_22() {
    delta(17, 22)
}
#[test]
fn union_17_22() {
    union(17, 22)
}
#[test]
fn delta_17_23() {
    delta(17, 23)
}
#[test]
fn union_17_23() {
    union(17, 23)
}
#[test]
fn delta_17_24() {
    delta(17, 24)
}
#[test]
fn union_17_24() {
    union(17, 24)
}
#[test]
fn delta_17_25() {
    delta(17, 25)
}
#[test]
fn union_17_25() {
    union(17, 25)
}
#[test]
fn delta_17_26() {
    delta(17, 26)
}
#[test]
fn union_17_26() {
    union(17, 26)
}
#[test]
fn delta_17_27() {
    delta(17, 27)
}
#[test]
fn union_17_27() {
    union(17, 27)
}
#[test]
fn delta_17_28() {
    delta(17, 28)
}
#[test]
fn union_17_28() {
    union(17, 28)
}
#[test]
fn delta_17_29() {
    delta(17, 29)
}
#[test]
fn union_17_29() {
    union(17, 29)
}
#[test]
fn delta_17_30() {
    delta(17, 30)
}
#[test]
fn union_17_30() {
    union(17, 30)
}
#[test]
fn delta_17_31() {
    delta(17, 31)
}
#[test]
fn union_17_31() {
    union(17, 31)
}
#[test]
fn delta_17_32() {
    delta(17, 32)
}
#[test]
fn union_17_32() {
    union(17, 32)
}
#[test]
fn delta_17_33() {
    delta(17, 33)
}
#[test]
fn union_17_33() {
    union(17, 33)
}
#[test]
fn delta_17_34() {
    delta(17, 34)
}
#[test]
fn union_17_34() {
    union(17, 34)
}
#[test]
fn delta_17_35() {
    delta(17, 35)
}
#[test]
fn union_17_35() {
    union(17, 35)
}
#[test]
fn delta_17_36() {
    delta(17, 36)
}
#[test]
fn union_17_36() {
    union(17, 36)
}
#[test]
fn delta_17_37() {
    delta(17, 37)
}
#[test]
fn union_17_37() {
    union(17, 37)
}
#[test]
fn delta_17_38() {
    delta(17, 38)
}
#[test]
fn union_17_38() {
    union(17, 38)
}
#[test]
fn delta_17_39() {
    delta(17, 39)
}
#[test]
fn union_17_39() {
    union(17, 39)
}
#[test]
fn delta_17_40() {
    delta(17, 40)
}
#[test]
fn union_17_40() {
    union(17, 40)
}
#[test]
fn delta_17_41() {
    delta(17, 41)
}
#[test]
fn union_17_41() {
    union(17, 41)
}
#[test]
fn delta_17_42() {
    delta(17, 42)
}
#[test]
fn union_17_42() {
    union(17, 42)
}
#[test]
fn delta_17_43() {
    delta(17, 43)
}
#[test]
fn union_17_43() {
    union(17, 43)
}
#[test]
fn delta_17_44() {
    delta(17, 44)
}
#[test]
fn union_17_44() {
    union(17, 44)
}
#[test]
fn delta_17_45() {
    delta(17, 45)
}
#[test]
fn union_17_45() {
    union(17, 45)
}
#[test]
fn delta_17_46() {
    delta(17, 46)
}
#[test]
fn union_17_46() {
    union(17, 46)
}
#[test]
fn delta_17_47() {
    delta(17, 47)
}
#[test]
fn union_17_47() {
    union(17, 47)
}
#[test]
fn delta_17_48() {
    delta(17, 48)
}
#[test]
fn union_17_48() {
    union(17, 48)
}
#[test]
fn delta_17_49() {
    delta(17, 49)
}
#[test]
fn union_17_49() {
    union(17, 49)
}
#[test]
fn delta_17_50() {
    delta(17, 50)
}
#[test]
fn union_17_50() {
    union(17, 50)
}
#[test]
fn delta_17_51() {
    delta(17, 51)
}
#[test]
fn union_17_51() {
    union(17, 51)
}
#[test]
fn delta_17_52() {
    delta(17, 52)
}
#[test]
fn union_17_52() {
    union(17, 52)
}
#[test]
fn delta_17_53() {
    delta(17, 53)
}
#[test]
fn union_17_53() {
    union(17, 53)
}
#[test]
fn delta_17_54() {
    delta(17, 54)
}
#[test]
fn union_17_54() {
    union(17, 54)
}
#[test]
fn delta_17_55() {
    delta(17, 55)
}
#[test]
fn union_17_55() {
    union(17, 55)
}
#[test]
fn delta_17_56() {
    delta(17, 56)
}
#[test]
fn union_17_56() {
    union(17, 56)
}
#[test]
fn delta_17_57() {
    delta(17, 57)
}
#[test]
fn union_17_57() {
    union(17, 57)
}
#[test]
fn delta_17_58() {
    delta(17, 58)
}
#[test]
fn union_17_58() {
    union(17, 58)
}
#[test]
fn delta_17_59() {
    delta(17, 59)
}
#[test]
fn union_17_59() {
    union(17, 59)
}
#[test]
fn delta_17_60() {
    delta(17, 60)
}
#[test]
fn union_17_60() {
    union(17, 60)
}
#[test]
fn delta_17_61() {
    delta(17, 61)
}
#[test]
fn union_17_61() {
    union(17, 61)
}
#[test]
fn delta_17_62() {
    delta(17, 62)
}
#[test]
fn union_17_62() {
    union(17, 62)
}
#[test]
fn delta_17_63() {
    delta(17, 63)
}
#[test]
fn union_17_63() {
    union(17, 63)
}
#[test]
fn delta_18_00() {
    delta(18, 0)
}
#[test]
fn union_18_00() {
    union(18, 0)
}
#[test]
fn delta_18_01() {
    delta(18, 1)
}
#[test]
fn union_18_01() {
    union(18, 1)
}
#[test]
fn delta_18_02() {
    delta(18, 2)
}
#[test]
fn union_18_02() {
    union(18, 2)
}
#[test]
fn delta_18_03() {
    delta(18, 3)
}
#[test]
fn union_18_03() {
    union(18, 3)
}
#[test]
fn delta_18_04() {
    delta(18, 4)
}
#[test]
fn union_18_04() {
    union(18, 4)
}
#[test]
fn delta_18_05() {
    delta(18, 5)
}
#[test]
fn union_18_05() {
    union(18, 5)
}
#[test]
fn delta_18_06() {
    delta(18, 6)
}
#[test]
fn union_18_06() {
    union(18, 6)
}
#[test]
fn delta_18_07() {
    delta(18, 7)
}
#[test]
fn union_18_07() {
    union(18, 7)
}
#[test]
fn delta_18_08() {
    delta(18, 8)
}
#[test]
fn union_18_08() {
    union(18, 8)
}
#[test]
fn delta_18_09() {
    delta(18, 9)
}
#[test]
fn union_18_09() {
    union(18, 9)
}
#[test]
fn delta_18_10() {
    delta(18, 10)
}
#[test]
fn union_18_10() {
    union(18, 10)
}
#[test]
fn delta_18_11() {
    delta(18, 11)
}
#[test]
fn union_18_11() {
    union(18, 11)
}
#[test]
fn delta_18_12() {
    delta(18, 12)
}
#[test]
fn union_18_12() {
    union(18, 12)
}
#[test]
fn delta_18_13() {
    delta(18, 13)
}
#[test]
fn union_18_13() {
    union(18, 13)
}
#[test]
fn delta_18_14() {
    delta(18, 14)
}
#[test]
fn union_18_14() {
    union(18, 14)
}
#[test]
fn delta_18_15() {
    delta(18, 15)
}
#[test]
fn union_18_15() {
    union(18, 15)
}
#[test]
fn delta_18_16() {
    delta(18, 16)
}
#[test]
fn union_18_16() {
    union(18, 16)
}
#[test]
fn delta_18_17() {
    delta(18, 17)
}
#[test]
fn union_18_17() {
    union(18, 17)
}
#[test]
fn delta_18_18() {
    delta(18, 18)
}
#[test]
fn union_18_18() {
    union(18, 18)
}
#[test]
fn delta_18_19() {
    delta(18, 19)
}
#[test]
fn union_18_19() {
    union(18, 19)
}
#[test]
fn delta_18_20() {
    delta(18, 20)
}
#[test]
fn union_18_20() {
    union(18, 20)
}
#[test]
fn delta_18_21() {
    delta(18, 21)
}
#[test]
fn union_18_21() {
    union(18, 21)
}
#[test]
fn delta_18_22() {
    delta(18, 22)
}
#[test]
fn union_18_22() {
    union(18, 22)
}
#[test]
fn delta_18_23() {
    delta(18, 23)
}
#[test]
fn union_18_23() {
    union(18, 23)
}
#[test]
fn delta_18_24() {
    delta(18, 24)
}
#[test]
fn union_18_24() {
    union(18, 24)
}
#[test]
fn delta_18_25() {
    delta(18, 25)
}
#[test]
fn union_18_25() {
    union(18, 25)
}
#[test]
fn delta_18_26() {
    delta(18, 26)
}
#[test]
fn union_18_26() {
    union(18, 26)
}
#[test]
fn delta_18_27() {
    delta(18, 27)
}
#[test]
fn union_18_27() {
    union(18, 27)
}
#[test]
fn delta_18_28() {
    delta(18, 28)
}
#[test]
fn union_18_28() {
    union(18, 28)
}
#[test]
fn delta_18_29() {
    delta(18, 29)
}
#[test]
fn union_18_29() {
    union(18, 29)
}
#[test]
fn delta_18_30() {
    delta(18, 30)
}
#[test]
fn union_18_30() {
    union(18, 30)
}
#[test]
fn delta_18_31() {
    delta(18, 31)
}
#[test]
fn union_18_31() {
    union(18, 31)
}
#[test]
fn delta_18_32() {
    delta(18, 32)
}
#[test]
fn union_18_32() {
    union(18, 32)
}
#[test]
fn delta_18_33() {
    delta(18, 33)
}
#[test]
fn union_18_33() {
    union(18, 33)
}
#[test]
fn delta_18_34() {
    delta(18, 34)
}
#[test]
fn union_18_34() {
    union(18, 34)
}
#[test]
fn delta_18_35() {
    delta(18, 35)
}
#[test]
fn union_18_35() {
    union(18, 35)
}
#[test]
fn delta_18_36() {
    delta(18, 36)
}
#[test]
fn union_18_36() {
    union(18, 36)
}
#[test]
fn delta_18_37() {
    delta(18, 37)
}
#[test]
fn union_18_37() {
    union(18, 37)
}
#[test]
fn delta_18_38() {
    delta(18, 38)
}
#[test]
fn union_18_38() {
    union(18, 38)
}
#[test]
fn delta_18_39() {
    delta(18, 39)
}
#[test]
fn union_18_39() {
    union(18, 39)
}
#[test]
fn delta_18_40() {
    delta(18, 40)
}
#[test]
fn union_18_40() {
    union(18, 40)
}
#[test]
fn delta_18_41() {
    delta(18, 41)
}
#[test]
fn union_18_41() {
    union(18, 41)
}
#[test]
fn delta_18_42() {
    delta(18, 42)
}
#[test]
fn union_18_42() {
    union(18, 42)
}
#[test]
fn delta_18_43() {
    delta(18, 43)
}
#[test]
fn union_18_43() {
    union(18, 43)
}
#[test]
fn delta_18_44() {
    delta(18, 44)
}
#[test]
fn union_18_44() {
    union(18, 44)
}
#[test]
fn delta_18_45() {
    delta(18, 45)
}
#[test]
fn union_18_45() {
    union(18, 45)
}
#[test]
fn delta_18_46() {
    delta(18, 46)
}
#[test]
fn union_18_46() {
    union(18, 46)
}
#[test]
fn delta_18_47() {
    delta(18, 47)
}
#[test]
fn union_18_47() {
    union(18, 47)
}
#[test]
fn delta_18_48() {
    delta(18, 48)
}
#[test]
fn union_18_48() {
    union(18, 48)
}
#[test]
fn delta_18_49() {
    delta(18, 49)
}
#[test]
fn union_18_49() {
    union(18, 49)
}
#[test]
fn delta_18_50() {
    delta(18, 50)
}
#[test]
fn union_18_50() {
    union(18, 50)
}
#[test]
fn delta_18_51() {
    delta(18, 51)
}
#[test]
fn union_18_51() {
    union(18, 51)
}
#[test]
fn delta_18_52() {
    delta(18, 52)
}
#[test]
fn union_18_52() {
    union(18, 52)
}
#[test]
fn delta_18_53() {
    delta(18, 53)
}
#[test]
fn union_18_53() {
    union(18, 53)
}
#[test]
fn delta_18_54() {
    delta(18, 54)
}
#[test]
fn union_18_54() {
    union(18, 54)
}
#[test]
fn delta_18_55() {
    delta(18, 55)
}
#[test]
fn union_18_55() {
    union(18, 55)
}
#[test]
fn delta_18_56() {
    delta(18, 56)
}
#[test]
fn union_18_56() {
    union(18, 56)
}
#[test]
fn delta_18_57() {
    delta(18, 57)
}
#[test]
fn union_18_57() {
    union(18, 57)
}
#[test]
fn delta_18_58() {
    delta(18, 58)
}
#[test]
fn union_18_58() {
    union(18, 58)
}
#[test]
fn delta_18_59() {
    delta(18, 59)
}
#[test]
fn union_18_59() {
    union(18, 59)
}
#[test]
fn delta_18_60() {
    delta(18, 60)
}
#[test]
fn union_18_60() {
    union(18, 60)
}
#[test]
fn delta_18_61() {
    delta(18, 61)
}
#[test]
fn union_18_61() {
    union(18, 61)
}
#[test]
fn delta_18_62() {
    delta(18, 62)
}
#[test]
fn union_18_62() {
    union(18, 62)
}
#[test]
fn delta_18_63() {
    delta(18, 63)
}
#[test]
fn union_18_63() {
    union(18, 63)
}
#[test]
fn delta_19_00() {
    delta(19, 0)
}
#[test]
fn union_19_00() {
    union(19, 0)
}
#[test]
fn delta_19_01() {
    delta(19, 1)
}
#[test]
fn union_19_01() {
    union(19, 1)
}
#[test]
fn delta_19_02() {
    delta(19, 2)
}
#[test]
fn union_19_02() {
    union(19, 2)
}
#[test]
fn delta_19_03() {
    delta(19, 3)
}
#[test]
fn union_19_03() {
    union(19, 3)
}
#[test]
fn delta_19_04() {
    delta(19, 4)
}
#[test]
fn union_19_04() {
    union(19, 4)
}
#[test]
fn delta_19_05() {
    delta(19, 5)
}
#[test]
fn union_19_05() {
    union(19, 5)
}
#[test]
fn delta_19_06() {
    delta(19, 6)
}
#[test]
fn union_19_06() {
    union(19, 6)
}
#[test]
fn delta_19_07() {
    delta(19, 7)
}
#[test]
fn union_19_07() {
    union(19, 7)
}
#[test]
fn delta_19_08() {
    delta(19, 8)
}
#[test]
fn union_19_08() {
    union(19, 8)
}
#[test]
fn delta_19_09() {
    delta(19, 9)
}
#[test]
fn union_19_09() {
    union(19, 9)
}
#[test]
fn delta_19_10() {
    delta(19, 10)
}
#[test]
fn union_19_10() {
    union(19, 10)
}
#[test]
fn delta_19_11() {
    delta(19, 11)
}
#[test]
fn union_19_11() {
    union(19, 11)
}
#[test]
fn delta_19_12() {
    delta(19, 12)
}
#[test]
fn union_19_12() {
    union(19, 12)
}
#[test]
fn delta_19_13() {
    delta(19, 13)
}
#[test]
fn union_19_13() {
    union(19, 13)
}
#[test]
fn delta_19_14() {
    delta(19, 14)
}
#[test]
fn union_19_14() {
    union(19, 14)
}
#[test]
fn delta_19_15() {
    delta(19, 15)
}
#[test]
fn union_19_15() {
    union(19, 15)
}
#[test]
fn delta_19_16() {
    delta(19, 16)
}
#[test]
fn union_19_16() {
    union(19, 16)
}
#[test]
fn delta_19_17() {
    delta(19, 17)
}
#[test]
fn union_19_17() {
    union(19, 17)
}
#[test]
fn delta_19_18() {
    delta(19, 18)
}
#[test]
fn union_19_18() {
    union(19, 18)
}
#[test]
fn delta_19_19() {
    delta(19, 19)
}
#[test]
fn union_19_19() {
    union(19, 19)
}
#[test]
fn delta_19_20() {
    delta(19, 20)
}
#[test]
fn union_19_20() {
    union(19, 20)
}
#[test]
fn delta_19_21() {
    delta(19, 21)
}
#[test]
fn union_19_21() {
    union(19, 21)
}
#[test]
fn delta_19_22() {
    delta(19, 22)
}
#[test]
fn union_19_22() {
    union(19, 22)
}
#[test]
fn delta_19_23() {
    delta(19, 23)
}
#[test]
fn union_19_23() {
    union(19, 23)
}
#[test]
fn delta_19_24() {
    delta(19, 24)
}
#[test]
fn union_19_24() {
    union(19, 24)
}
#[test]
fn delta_19_25() {
    delta(19, 25)
}
#[test]
fn union_19_25() {
    union(19, 25)
}
#[test]
fn delta_19_26() {
    delta(19, 26)
}
#[test]
fn union_19_26() {
    union(19, 26)
}
#[test]
fn delta_19_27() {
    delta(19, 27)
}
#[test]
fn union_19_27() {
    union(19, 27)
}
#[test]
fn delta_19_28() {
    delta(19, 28)
}
#[test]
fn union_19_28() {
    union(19, 28)
}
#[test]
fn delta_19_29() {
    delta(19, 29)
}
#[test]
fn union_19_29() {
    union(19, 29)
}
#[test]
fn delta_19_30() {
    delta(19, 30)
}
#[test]
fn union_19_30() {
    union(19, 30)
}
#[test]
fn delta_19_31() {
    delta(19, 31)
}
#[test]
fn union_19_31() {
    union(19, 31)
}
#[test]
fn delta_19_32() {
    delta(19, 32)
}
#[test]
fn union_19_32() {
    union(19, 32)
}
#[test]
fn delta_19_33() {
    delta(19, 33)
}
#[test]
fn union_19_33() {
    union(19, 33)
}
#[test]
fn delta_19_34() {
    delta(19, 34)
}
#[test]
fn union_19_34() {
    union(19, 34)
}
#[test]
fn delta_19_35() {
    delta(19, 35)
}
#[test]
fn union_19_35() {
    union(19, 35)
}
#[test]
fn delta_19_36() {
    delta(19, 36)
}
#[test]
fn union_19_36() {
    union(19, 36)
}
#[test]
fn delta_19_37() {
    delta(19, 37)
}
#[test]
fn union_19_37() {
    union(19, 37)
}
#[test]
fn delta_19_38() {
    delta(19, 38)
}
#[test]
fn union_19_38() {
    union(19, 38)
}
#[test]
fn delta_19_39() {
    delta(19, 39)
}
#[test]
fn union_19_39() {
    union(19, 39)
}
#[test]
fn delta_19_40() {
    delta(19, 40)
}
#[test]
fn union_19_40() {
    union(19, 40)
}
#[test]
fn delta_19_41() {
    delta(19, 41)
}
#[test]
fn union_19_41() {
    union(19, 41)
}
#[test]
fn delta_19_42() {
    delta(19, 42)
}
#[test]
fn union_19_42() {
    union(19, 42)
}
#[test]
fn delta_19_43() {
    delta(19, 43)
}
#[test]
fn union_19_43() {
    union(19, 43)
}
#[test]
fn delta_19_44() {
    delta(19, 44)
}
#[test]
fn union_19_44() {
    union(19, 44)
}
#[test]
fn delta_19_45() {
    delta(19, 45)
}
#[test]
fn union_19_45() {
    union(19, 45)
}
#[test]
fn delta_19_46() {
    delta(19, 46)
}
#[test]
fn union_19_46() {
    union(19, 46)
}
#[test]
fn delta_19_47() {
    delta(19, 47)
}
#[test]
fn union_19_47() {
    union(19, 47)
}
#[test]
fn delta_19_48() {
    delta(19, 48)
}
#[test]
fn union_19_48() {
    union(19, 48)
}
#[test]
fn delta_19_49() {
    delta(19, 49)
}
#[test]
fn union_19_49() {
    union(19, 49)
}
#[test]
fn delta_19_50() {
    delta(19, 50)
}
#[test]
fn union_19_50() {
    union(19, 50)
}
#[test]
fn delta_19_51() {
    delta(19, 51)
}
#[test]
fn union_19_51() {
    union(19, 51)
}
#[test]
fn delta_19_52() {
    delta(19, 52)
}
#[test]
fn union_19_52() {
    union(19, 52)
}
#[test]
fn delta_19_53() {
    delta(19, 53)
}
#[test]
fn union_19_53() {
    union(19, 53)
}
#[test]
fn delta_19_54() {
    delta(19, 54)
}
#[test]
fn union_19_54() {
    union(19, 54)
}
#[test]
fn delta_19_55() {
    delta(19, 55)
}
#[test]
fn union_19_55() {
    union(19, 55)
}
#[test]
fn delta_19_56() {
    delta(19, 56)
}
#[test]
fn union_19_56() {
    union(19, 56)
}
#[test]
fn delta_19_57() {
    delta(19, 57)
}
#[test]
fn union_19_57() {
    union(19, 57)
}
#[test]
fn delta_19_58() {
    delta(19, 58)
}
#[test]
fn union_19_58() {
    union(19, 58)
}
#[test]
fn delta_19_59() {
    delta(19, 59)
}
#[test]
fn union_19_59() {
    union(19, 59)
}
#[test]
fn delta_19_60() {
    delta(19, 60)
}
#[test]
fn union_19_60() {
    union(19, 60)
}
#[test]
fn delta_19_61() {
    delta(19, 61)
}
#[test]
fn union_19_61() {
    union(19, 61)
}
#[test]
fn delta_19_62() {
    delta(19, 62)
}
#[test]
fn union_19_62() {
    union(19, 62)
}
#[test]
fn delta_19_63() {
    delta(19, 63)
}
#[test]
fn union_19_63() {
    union(19, 63)
}
#[test]
fn delta_20_00() {
    delta(20, 0)
}
#[test]
fn union_20_00() {
    union(20, 0)
}
#[test]
fn delta_20_01() {
    delta(20, 1)
}
#[test]
fn union_20_01() {
    union(20, 1)
}
#[test]
fn delta_20_02() {
    delta(20, 2)
}
#[test]
fn union_20_02() {
    union(20, 2)
}
#[test]
fn delta_20_03() {
    delta(20, 3)
}
#[test]
fn union_20_03() {
    union(20, 3)
}
#[test]
fn delta_20_04() {
    delta(20, 4)
}
#[test]
fn union_20_04() {
    union(20, 4)
}
#[test]
fn delta_20_05() {
    delta(20, 5)
}
#[test]
fn union_20_05() {
    union(20, 5)
}
#[test]
fn delta_20_06() {
    delta(20, 6)
}
#[test]
fn union_20_06() {
    union(20, 6)
}
#[test]
fn delta_20_07() {
    delta(20, 7)
}
#[test]
fn union_20_07() {
    union(20, 7)
}
#[test]
fn delta_20_08() {
    delta(20, 8)
}
#[test]
fn union_20_08() {
    union(20, 8)
}
#[test]
fn delta_20_09() {
    delta(20, 9)
}
#[test]
fn union_20_09() {
    union(20, 9)
}
#[test]
fn delta_20_10() {
    delta(20, 10)
}
#[test]
fn union_20_10() {
    union(20, 10)
}
#[test]
fn delta_20_11() {
    delta(20, 11)
}
#[test]
fn union_20_11() {
    union(20, 11)
}
#[test]
fn delta_20_12() {
    delta(20, 12)
}
#[test]
fn union_20_12() {
    union(20, 12)
}
#[test]
fn delta_20_13() {
    delta(20, 13)
}
#[test]
fn union_20_13() {
    union(20, 13)
}
#[test]
fn delta_20_14() {
    delta(20, 14)
}
#[test]
fn union_20_14() {
    union(20, 14)
}
#[test]
fn delta_20_15() {
    delta(20, 15)
}
#[test]
fn union_20_15() {
    union(20, 15)
}
#[test]
fn delta_20_16() {
    delta(20, 16)
}
#[test]
fn union_20_16() {
    union(20, 16)
}
#[test]
fn delta_20_17() {
    delta(20, 17)
}
#[test]
fn union_20_17() {
    union(20, 17)
}
#[test]
fn delta_20_18() {
    delta(20, 18)
}
#[test]
fn union_20_18() {
    union(20, 18)
}
#[test]
fn delta_20_19() {
    delta(20, 19)
}
#[test]
fn union_20_19() {
    union(20, 19)
}
#[test]
fn delta_20_20() {
    delta(20, 20)
}
#[test]
fn union_20_20() {
    union(20, 20)
}
#[test]
fn delta_20_21() {
    delta(20, 21)
}
#[test]
fn union_20_21() {
    union(20, 21)
}
#[test]
fn delta_20_22() {
    delta(20, 22)
}
#[test]
fn union_20_22() {
    union(20, 22)
}
#[test]
fn delta_20_23() {
    delta(20, 23)
}
#[test]
fn union_20_23() {
    union(20, 23)
}
#[test]
fn delta_20_24() {
    delta(20, 24)
}
#[test]
fn union_20_24() {
    union(20, 24)
}
#[test]
fn delta_20_25() {
    delta(20, 25)
}
#[test]
fn union_20_25() {
    union(20, 25)
}
#[test]
fn delta_20_26() {
    delta(20, 26)
}
#[test]
fn union_20_26() {
    union(20, 26)
}
#[test]
fn delta_20_27() {
    delta(20, 27)
}
#[test]
fn union_20_27() {
    union(20, 27)
}
#[test]
fn delta_20_28() {
    delta(20, 28)
}
#[test]
fn union_20_28() {
    union(20, 28)
}
#[test]
fn delta_20_29() {
    delta(20, 29)
}
#[test]
fn union_20_29() {
    union(20, 29)
}
#[test]
fn delta_20_30() {
    delta(20, 30)
}
#[test]
fn union_20_30() {
    union(20, 30)
}
#[test]
fn delta_20_31() {
    delta(20, 31)
}
#[test]
fn union_20_31() {
    union(20, 31)
}
#[test]
fn delta_20_32() {
    delta(20, 32)
}
#[test]
fn union_20_32() {
    union(20, 32)
}
#[test]
fn delta_20_33() {
    delta(20, 33)
}
#[test]
fn union_20_33() {
    union(20, 33)
}
#[test]
fn delta_20_34() {
    delta(20, 34)
}
#[test]
fn union_20_34() {
    union(20, 34)
}
#[test]
fn delta_20_35() {
    delta(20, 35)
}
#[test]
fn union_20_35() {
    union(20, 35)
}
#[test]
fn delta_20_36() {
    delta(20, 36)
}
#[test]
fn union_20_36() {
    union(20, 36)
}
#[test]
fn delta_20_37() {
    delta(20, 37)
}
#[test]
fn union_20_37() {
    union(20, 37)
}
#[test]
fn delta_20_38() {
    delta(20, 38)
}
#[test]
fn union_20_38() {
    union(20, 38)
}
#[test]
fn delta_20_39() {
    delta(20, 39)
}
#[test]
fn union_20_39() {
    union(20, 39)
}
#[test]
fn delta_20_40() {
    delta(20, 40)
}
#[test]
fn union_20_40() {
    union(20, 40)
}
#[test]
fn delta_20_41() {
    delta(20, 41)
}
#[test]
fn union_20_41() {
    union(20, 41)
}
#[test]
fn delta_20_42() {
    delta(20, 42)
}
#[test]
fn union_20_42() {
    union(20, 42)
}
#[test]
fn delta_20_43() {
    delta(20, 43)
}
#[test]
fn union_20_43() {
    union(20, 43)
}
#[test]
fn delta_20_44() {
    delta(20, 44)
}
#[test]
fn union_20_44() {
    union(20, 44)
}
#[test]
fn delta_20_45() {
    delta(20, 45)
}
#[test]
fn union_20_45() {
    union(20, 45)
}
#[test]
fn delta_20_46() {
    delta(20, 46)
}
#[test]
fn union_20_46() {
    union(20, 46)
}
#[test]
fn delta_20_47() {
    delta(20, 47)
}
#[test]
fn union_20_47() {
    union(20, 47)
}
#[test]
fn delta_20_48() {
    delta(20, 48)
}
#[test]
fn union_20_48() {
    union(20, 48)
}
#[test]
fn delta_20_49() {
    delta(20, 49)
}
#[test]
fn union_20_49() {
    union(20, 49)
}
#[test]
fn delta_20_50() {
    delta(20, 50)
}
#[test]
fn union_20_50() {
    union(20, 50)
}
#[test]
fn delta_20_51() {
    delta(20, 51)
}
#[test]
fn union_20_51() {
    union(20, 51)
}
#[test]
fn delta_20_52() {
    delta(20, 52)
}
#[test]
fn union_20_52() {
    union(20, 52)
}
#[test]
fn delta_20_53() {
    delta(20, 53)
}
#[test]
fn union_20_53() {
    union(20, 53)
}
#[test]
fn delta_20_54() {
    delta(20, 54)
}
#[test]
fn union_20_54() {
    union(20, 54)
}
#[test]
fn delta_20_55() {
    delta(20, 55)
}
#[test]
fn union_20_55() {
    union(20, 55)
}
#[test]
fn delta_20_56() {
    delta(20, 56)
}
#[test]
fn union_20_56() {
    union(20, 56)
}
#[test]
fn delta_20_57() {
    delta(20, 57)
}
#[test]
fn union_20_57() {
    union(20, 57)
}
#[test]
fn delta_20_58() {
    delta(20, 58)
}
#[test]
fn union_20_58() {
    union(20, 58)
}
#[test]
fn delta_20_59() {
    delta(20, 59)
}
#[test]
fn union_20_59() {
    union(20, 59)
}
#[test]
fn delta_20_60() {
    delta(20, 60)
}
#[test]
fn union_20_60() {
    union(20, 60)
}
#[test]
fn delta_20_61() {
    delta(20, 61)
}
#[test]
fn union_20_61() {
    union(20, 61)
}
#[test]
fn delta_20_62() {
    delta(20, 62)
}
#[test]
fn union_20_62() {
    union(20, 62)
}
#[test]
fn delta_20_63() {
    delta(20, 63)
}
#[test]
fn union_20_63() {
    union(20, 63)
}
#[test]
fn delta_21_00() {
    delta(21, 0)
}
#[test]
fn union_21_00() {
    union(21, 0)
}
#[test]
fn delta_21_01() {
    delta(21, 1)
}
#[test]
fn union_21_01() {
    union(21, 1)
}
#[test]
fn delta_21_02() {
    delta(21, 2)
}
#[test]
fn union_21_02() {
    union(21, 2)
}
#[test]
fn delta_21_03() {
    delta(21, 3)
}
#[test]
fn union_21_03() {
    union(21, 3)
}
#[test]
fn delta_21_04() {
    delta(21, 4)
}
#[test]
fn union_21_04() {
    union(21, 4)
}
#[test]
fn delta_21_05() {
    delta(21, 5)
}
#[test]
fn union_21_05() {
    union(21, 5)
}
#[test]
fn delta_21_06() {
    delta(21, 6)
}
#[test]
fn union_21_06() {
    union(21, 6)
}
#[test]
fn delta_21_07() {
    delta(21, 7)
}
#[test]
fn union_21_07() {
    union(21, 7)
}
#[test]
fn delta_21_08() {
    delta(21, 8)
}
#[test]
fn union_21_08() {
    union(21, 8)
}
#[test]
fn delta_21_09() {
    delta(21, 9)
}
#[test]
fn union_21_09() {
    union(21, 9)
}
#[test]
fn delta_21_10() {
    delta(21, 10)
}
#[test]
fn union_21_10() {
    union(21, 10)
}
#[test]
fn delta_21_11() {
    delta(21, 11)
}
#[test]
fn union_21_11() {
    union(21, 11)
}
#[test]
fn delta_21_12() {
    delta(21, 12)
}
#[test]
fn union_21_12() {
    union(21, 12)
}
#[test]
fn delta_21_13() {
    delta(21, 13)
}
#[test]
fn union_21_13() {
    union(21, 13)
}
#[test]
fn delta_21_14() {
    delta(21, 14)
}
#[test]
fn union_21_14() {
    union(21, 14)
}
#[test]
fn delta_21_15() {
    delta(21, 15)
}
#[test]
fn union_21_15() {
    union(21, 15)
}
#[test]
fn delta_21_16() {
    delta(21, 16)
}
#[test]
fn union_21_16() {
    union(21, 16)
}
#[test]
fn delta_21_17() {
    delta(21, 17)
}
#[test]
fn union_21_17() {
    union(21, 17)
}
#[test]
fn delta_21_18() {
    delta(21, 18)
}
#[test]
fn union_21_18() {
    union(21, 18)
}
#[test]
fn delta_21_19() {
    delta(21, 19)
}
#[test]
fn union_21_19() {
    union(21, 19)
}
#[test]
fn delta_21_20() {
    delta(21, 20)
}
#[test]
fn union_21_20() {
    union(21, 20)
}
#[test]
fn delta_21_21() {
    delta(21, 21)
}
#[test]
fn union_21_21() {
    union(21, 21)
}
#[test]
fn delta_21_22() {
    delta(21, 22)
}
#[test]
fn union_21_22() {
    union(21, 22)
}
#[test]
fn delta_21_23() {
    delta(21, 23)
}
#[test]
fn union_21_23() {
    union(21, 23)
}
#[test]
fn delta_21_24() {
    delta(21, 24)
}
#[test]
fn union_21_24() {
    union(21, 24)
}
#[test]
fn delta_21_25() {
    delta(21, 25)
}
#[test]
fn union_21_25() {
    union(21, 25)
}
#[test]
fn delta_21_26() {
    delta(21, 26)
}
#[test]
fn union_21_26() {
    union(21, 26)
}
#[test]
fn delta_21_27() {
    delta(21, 27)
}
#[test]
fn union_21_27() {
    union(21, 27)
}
#[test]
fn delta_21_28() {
    delta(21, 28)
}
#[test]
fn union_21_28() {
    union(21, 28)
}
#[test]
fn delta_21_29() {
    delta(21, 29)
}
#[test]
fn union_21_29() {
    union(21, 29)
}
#[test]
fn delta_21_30() {
    delta(21, 30)
}
#[test]
fn union_21_30() {
    union(21, 30)
}
#[test]
fn delta_21_31() {
    delta(21, 31)
}
#[test]
fn union_21_31() {
    union(21, 31)
}
#[test]
fn delta_21_32() {
    delta(21, 32)
}
#[test]
fn union_21_32() {
    union(21, 32)
}
#[test]
fn delta_21_33() {
    delta(21, 33)
}
#[test]
fn union_21_33() {
    union(21, 33)
}
#[test]
fn delta_21_34() {
    delta(21, 34)
}
#[test]
fn union_21_34() {
    union(21, 34)
}
#[test]
fn delta_21_35() {
    delta(21, 35)
}
#[test]
fn union_21_35() {
    union(21, 35)
}
#[test]
fn delta_21_36() {
    delta(21, 36)
}
#[test]
fn union_21_36() {
    union(21, 36)
}
#[test]
fn delta_21_37() {
    delta(21, 37)
}
#[test]
fn union_21_37() {
    union(21, 37)
}
#[test]
fn delta_21_38() {
    delta(21, 38)
}
#[test]
fn union_21_38() {
    union(21, 38)
}
#[test]
fn delta_21_39() {
    delta(21, 39)
}
#[test]
fn union_21_39() {
    union(21, 39)
}
#[test]
fn delta_21_40() {
    delta(21, 40)
}
#[test]
fn union_21_40() {
    union(21, 40)
}
#[test]
fn delta_21_41() {
    delta(21, 41)
}
#[test]
fn union_21_41() {
    union(21, 41)
}
#[test]
fn delta_21_42() {
    delta(21, 42)
}
#[test]
fn union_21_42() {
    union(21, 42)
}
#[test]
fn delta_21_43() {
    delta(21, 43)
}
#[test]
fn union_21_43() {
    union(21, 43)
}
#[test]
fn delta_21_44() {
    delta(21, 44)
}
#[test]
fn union_21_44() {
    union(21, 44)
}
#[test]
fn delta_21_45() {
    delta(21, 45)
}
#[test]
fn union_21_45() {
    union(21, 45)
}
#[test]
fn delta_21_46() {
    delta(21, 46)
}
#[test]
fn union_21_46() {
    union(21, 46)
}
#[test]
fn delta_21_47() {
    delta(21, 47)
}
#[test]
fn union_21_47() {
    union(21, 47)
}
#[test]
fn delta_21_48() {
    delta(21, 48)
}
#[test]
fn union_21_48() {
    union(21, 48)
}
#[test]
fn delta_21_49() {
    delta(21, 49)
}
#[test]
fn union_21_49() {
    union(21, 49)
}
#[test]
fn delta_21_50() {
    delta(21, 50)
}
#[test]
fn union_21_50() {
    union(21, 50)
}
#[test]
fn delta_21_51() {
    delta(21, 51)
}
#[test]
fn union_21_51() {
    union(21, 51)
}
#[test]
fn delta_21_52() {
    delta(21, 52)
}
#[test]
fn union_21_52() {
    union(21, 52)
}
#[test]
fn delta_21_53() {
    delta(21, 53)
}
#[test]
fn union_21_53() {
    union(21, 53)
}
#[test]
fn delta_21_54() {
    delta(21, 54)
}
#[test]
fn union_21_54() {
    union(21, 54)
}
#[test]
fn delta_21_55() {
    delta(21, 55)
}
#[test]
fn union_21_55() {
    union(21, 55)
}
#[test]
fn delta_21_56() {
    delta(21, 56)
}
#[test]
fn union_21_56() {
    union(21, 56)
}
#[test]
fn delta_21_57() {
    delta(21, 57)
}
#[test]
fn union_21_57() {
    union(21, 57)
}
#[test]
fn delta_21_58() {
    delta(21, 58)
}
#[test]
fn union_21_58() {
    union(21, 58)
}
#[test]
fn delta_21_59() {
    delta(21, 59)
}
#[test]
fn union_21_59() {
    union(21, 59)
}
#[test]
fn delta_21_60() {
    delta(21, 60)
}
#[test]
fn union_21_60() {
    union(21, 60)
}
#[test]
fn delta_21_61() {
    delta(21, 61)
}
#[test]
fn union_21_61() {
    union(21, 61)
}
#[test]
fn delta_21_62() {
    delta(21, 62)
}
#[test]
fn union_21_62() {
    union(21, 62)
}
#[test]
fn delta_21_63() {
    delta(21, 63)
}
#[test]
fn union_21_63() {
    union(21, 63)
}
#[test]
fn delta_22_00() {
    delta(22, 0)
}
#[test]
fn union_22_00() {
    union(22, 0)
}
#[test]
fn delta_22_01() {
    delta(22, 1)
}
#[test]
fn union_22_01() {
    union(22, 1)
}
#[test]
fn delta_22_02() {
    delta(22, 2)
}
#[test]
fn union_22_02() {
    union(22, 2)
}
#[test]
fn delta_22_03() {
    delta(22, 3)
}
#[test]
fn union_22_03() {
    union(22, 3)
}
#[test]
fn delta_22_04() {
    delta(22, 4)
}
#[test]
fn union_22_04() {
    union(22, 4)
}
#[test]
fn delta_22_05() {
    delta(22, 5)
}
#[test]
fn union_22_05() {
    union(22, 5)
}
#[test]
fn delta_22_06() {
    delta(22, 6)
}
#[test]
fn union_22_06() {
    union(22, 6)
}
#[test]
fn delta_22_07() {
    delta(22, 7)
}
#[test]
fn union_22_07() {
    union(22, 7)
}
#[test]
fn delta_22_08() {
    delta(22, 8)
}
#[test]
fn union_22_08() {
    union(22, 8)
}
#[test]
fn delta_22_09() {
    delta(22, 9)
}
#[test]
fn union_22_09() {
    union(22, 9)
}
#[test]
fn delta_22_10() {
    delta(22, 10)
}
#[test]
fn union_22_10() {
    union(22, 10)
}
#[test]
fn delta_22_11() {
    delta(22, 11)
}
#[test]
fn union_22_11() {
    union(22, 11)
}
#[test]
fn delta_22_12() {
    delta(22, 12)
}
#[test]
fn union_22_12() {
    union(22, 12)
}
#[test]
fn delta_22_13() {
    delta(22, 13)
}
#[test]
fn union_22_13() {
    union(22, 13)
}
#[test]
fn delta_22_14() {
    delta(22, 14)
}
#[test]
fn union_22_14() {
    union(22, 14)
}
#[test]
fn delta_22_15() {
    delta(22, 15)
}
#[test]
fn union_22_15() {
    union(22, 15)
}
#[test]
fn delta_22_16() {
    delta(22, 16)
}
#[test]
fn union_22_16() {
    union(22, 16)
}
#[test]
fn delta_22_17() {
    delta(22, 17)
}
#[test]
fn union_22_17() {
    union(22, 17)
}
#[test]
fn delta_22_18() {
    delta(22, 18)
}
#[test]
fn union_22_18() {
    union(22, 18)
}
#[test]
fn delta_22_19() {
    delta(22, 19)
}
#[test]
fn union_22_19() {
    union(22, 19)
}
#[test]
fn delta_22_20() {
    delta(22, 20)
}
#[test]
fn union_22_20() {
    union(22, 20)
}
#[test]
fn delta_22_21() {
    delta(22, 21)
}
#[test]
fn union_22_21() {
    union(22, 21)
}
#[test]
fn delta_22_22() {
    delta(22, 22)
}
#[test]
fn union_22_22() {
    union(22, 22)
}
#[test]
fn delta_22_23() {
    delta(22, 23)
}
#[test]
fn union_22_23() {
    union(22, 23)
}
#[test]
fn delta_22_24() {
    delta(22, 24)
}
#[test]
fn union_22_24() {
    union(22, 24)
}
#[test]
fn delta_22_25() {
    delta(22, 25)
}
#[test]
fn union_22_25() {
    union(22, 25)
}
#[test]
fn delta_22_26() {
    delta(22, 26)
}
#[test]
fn union_22_26() {
    union(22, 26)
}
#[test]
fn delta_22_27() {
    delta(22, 27)
}
#[test]
fn union_22_27() {
    union(22, 27)
}
#[test]
fn delta_22_28() {
    delta(22, 28)
}
#[test]
fn union_22_28() {
    union(22, 28)
}
#[test]
fn delta_22_29() {
    delta(22, 29)
}
#[test]
fn union_22_29() {
    union(22, 29)
}
#[test]
fn delta_22_30() {
    delta(22, 30)
}
#[test]
fn union_22_30() {
    union(22, 30)
}
#[test]
fn delta_22_31() {
    delta(22, 31)
}
#[test]
fn union_22_31() {
    union(22, 31)
}
#[test]
fn delta_22_32() {
    delta(22, 32)
}
#[test]
fn union_22_32() {
    union(22, 32)
}
#[test]
fn delta_22_33() {
    delta(22, 33)
}
#[test]
fn union_22_33() {
    union(22, 33)
}
#[test]
fn delta_22_34() {
    delta(22, 34)
}
#[test]
fn union_22_34() {
    union(22, 34)
}
#[test]
fn delta_22_35() {
    delta(22, 35)
}
#[test]
fn union_22_35() {
    union(22, 35)
}
#[test]
fn delta_22_36() {
    delta(22, 36)
}
#[test]
fn union_22_36() {
    union(22, 36)
}
#[test]
fn delta_22_37() {
    delta(22, 37)
}
#[test]
fn union_22_37() {
    union(22, 37)
}
#[test]
fn delta_22_38() {
    delta(22, 38)
}
#[test]
fn union_22_38() {
    union(22, 38)
}
#[test]
fn delta_22_39() {
    delta(22, 39)
}
#[test]
fn union_22_39() {
    union(22, 39)
}
#[test]
fn delta_22_40() {
    delta(22, 40)
}
#[test]
fn union_22_40() {
    union(22, 40)
}
#[test]
fn delta_22_41() {
    delta(22, 41)
}
#[test]
fn union_22_41() {
    union(22, 41)
}
#[test]
fn delta_22_42() {
    delta(22, 42)
}
#[test]
fn union_22_42() {
    union(22, 42)
}
#[test]
fn delta_22_43() {
    delta(22, 43)
}
#[test]
fn union_22_43() {
    union(22, 43)
}
#[test]
fn delta_22_44() {
    delta(22, 44)
}
#[test]
fn union_22_44() {
    union(22, 44)
}
#[test]
fn delta_22_45() {
    delta(22, 45)
}
#[test]
fn union_22_45() {
    union(22, 45)
}
#[test]
fn delta_22_46() {
    delta(22, 46)
}
#[test]
fn union_22_46() {
    union(22, 46)
}
#[test]
fn delta_22_47() {
    delta(22, 47)
}
#[test]
fn union_22_47() {
    union(22, 47)
}
#[test]
fn delta_22_48() {
    delta(22, 48)
}
#[test]
fn union_22_48() {
    union(22, 48)
}
#[test]
fn delta_22_49() {
    delta(22, 49)
}
#[test]
fn union_22_49() {
    union(22, 49)
}
#[test]
fn delta_22_50() {
    delta(22, 50)
}
#[test]
fn union_22_50() {
    union(22, 50)
}
#[test]
fn delta_22_51() {
    delta(22, 51)
}
#[test]
fn union_22_51() {
    union(22, 51)
}
#[test]
fn delta_22_52() {
    delta(22, 52)
}
#[test]
fn union_22_52() {
    union(22, 52)
}
#[test]
fn delta_22_53() {
    delta(22, 53)
}
#[test]
fn union_22_53() {
    union(22, 53)
}
#[test]
fn delta_22_54() {
    delta(22, 54)
}
#[test]
fn union_22_54() {
    union(22, 54)
}
#[test]
fn delta_22_55() {
    delta(22, 55)
}
#[test]
fn union_22_55() {
    union(22, 55)
}
#[test]
fn delta_22_56() {
    delta(22, 56)
}
#[test]
fn union_22_56() {
    union(22, 56)
}
#[test]
fn delta_22_57() {
    delta(22, 57)
}
#[test]
fn union_22_57() {
    union(22, 57)
}
#[test]
fn delta_22_58() {
    delta(22, 58)
}
#[test]
fn union_22_58() {
    union(22, 58)
}
#[test]
fn delta_22_59() {
    delta(22, 59)
}
#[test]
fn union_22_59() {
    union(22, 59)
}
#[test]
fn delta_22_60() {
    delta(22, 60)
}
#[test]
fn union_22_60() {
    union(22, 60)
}
#[test]
fn delta_22_61() {
    delta(22, 61)
}
#[test]
fn union_22_61() {
    union(22, 61)
}
#[test]
fn delta_22_62() {
    delta(22, 62)
}
#[test]
fn union_22_62() {
    union(22, 62)
}
#[test]
fn delta_22_63() {
    delta(22, 63)
}
#[test]
fn union_22_63() {
    union(22, 63)
}
#[test]
fn delta_23_00() {
    delta(23, 0)
}
#[test]
fn union_23_00() {
    union(23, 0)
}
#[test]
fn delta_23_01() {
    delta(23, 1)
}
#[test]
fn union_23_01() {
    union(23, 1)
}
#[test]
fn delta_23_02() {
    delta(23, 2)
}
#[test]
fn union_23_02() {
    union(23, 2)
}
#[test]
fn delta_23_03() {
    delta(23, 3)
}
#[test]
fn union_23_03() {
    union(23, 3)
}
#[test]
fn delta_23_04() {
    delta(23, 4)
}
#[test]
fn union_23_04() {
    union(23, 4)
}
#[test]
fn delta_23_05() {
    delta(23, 5)
}
#[test]
fn union_23_05() {
    union(23, 5)
}
#[test]
fn delta_23_06() {
    delta(23, 6)
}
#[test]
fn union_23_06() {
    union(23, 6)
}
#[test]
fn delta_23_07() {
    delta(23, 7)
}
#[test]
fn union_23_07() {
    union(23, 7)
}
#[test]
fn delta_23_08() {
    delta(23, 8)
}
#[test]
fn union_23_08() {
    union(23, 8)
}
#[test]
fn delta_23_09() {
    delta(23, 9)
}
#[test]
fn union_23_09() {
    union(23, 9)
}
#[test]
fn delta_23_10() {
    delta(23, 10)
}
#[test]
fn union_23_10() {
    union(23, 10)
}
#[test]
fn delta_23_11() {
    delta(23, 11)
}
#[test]
fn union_23_11() {
    union(23, 11)
}
#[test]
fn delta_23_12() {
    delta(23, 12)
}
#[test]
fn union_23_12() {
    union(23, 12)
}
#[test]
fn delta_23_13() {
    delta(23, 13)
}
#[test]
fn union_23_13() {
    union(23, 13)
}
#[test]
fn delta_23_14() {
    delta(23, 14)
}
#[test]
fn union_23_14() {
    union(23, 14)
}
#[test]
fn delta_23_15() {
    delta(23, 15)
}
#[test]
fn union_23_15() {
    union(23, 15)
}
#[test]
fn delta_23_16() {
    delta(23, 16)
}
#[test]
fn union_23_16() {
    union(23, 16)
}
#[test]
fn delta_23_17() {
    delta(23, 17)
}
#[test]
fn union_23_17() {
    union(23, 17)
}
#[test]
fn delta_23_18() {
    delta(23, 18)
}
#[test]
fn union_23_18() {
    union(23, 18)
}
#[test]
fn delta_23_19() {
    delta(23, 19)
}
#[test]
fn union_23_19() {
    union(23, 19)
}
#[test]
fn delta_23_20() {
    delta(23, 20)
}
#[test]
fn union_23_20() {
    union(23, 20)
}
#[test]
fn delta_23_21() {
    delta(23, 21)
}
#[test]
fn union_23_21() {
    union(23, 21)
}
#[test]
fn delta_23_22() {
    delta(23, 22)
}
#[test]
fn union_23_22() {
    union(23, 22)
}
#[test]
fn delta_23_23() {
    delta(23, 23)
}
#[test]
fn union_23_23() {
    union(23, 23)
}
#[test]
fn delta_23_24() {
    delta(23, 24)
}
#[test]
fn union_23_24() {
    union(23, 24)
}
#[test]
fn delta_23_25() {
    delta(23, 25)
}
#[test]
fn union_23_25() {
    union(23, 25)
}
#[test]
fn delta_23_26() {
    delta(23, 26)
}
#[test]
fn union_23_26() {
    union(23, 26)
}
#[test]
fn delta_23_27() {
    delta(23, 27)
}
#[test]
fn union_23_27() {
    union(23, 27)
}
#[test]
fn delta_23_28() {
    delta(23, 28)
}
#[test]
fn union_23_28() {
    union(23, 28)
}
#[test]
fn delta_23_29() {
    delta(23, 29)
}
#[test]
fn union_23_29() {
    union(23, 29)
}
#[test]
fn delta_23_30() {
    delta(23, 30)
}
#[test]
fn union_23_30() {
    union(23, 30)
}
#[test]
fn delta_23_31() {
    delta(23, 31)
}
#[test]
fn union_23_31() {
    union(23, 31)
}
#[test]
fn delta_23_32() {
    delta(23, 32)
}
#[test]
fn union_23_32() {
    union(23, 32)
}
#[test]
fn delta_23_33() {
    delta(23, 33)
}
#[test]
fn union_23_33() {
    union(23, 33)
}
#[test]
fn delta_23_34() {
    delta(23, 34)
}
#[test]
fn union_23_34() {
    union(23, 34)
}
#[test]
fn delta_23_35() {
    delta(23, 35)
}
#[test]
fn union_23_35() {
    union(23, 35)
}
#[test]
fn delta_23_36() {
    delta(23, 36)
}
#[test]
fn union_23_36() {
    union(23, 36)
}
#[test]
fn delta_23_37() {
    delta(23, 37)
}
#[test]
fn union_23_37() {
    union(23, 37)
}
#[test]
fn delta_23_38() {
    delta(23, 38)
}
#[test]
fn union_23_38() {
    union(23, 38)
}
#[test]
fn delta_23_39() {
    delta(23, 39)
}
#[test]
fn union_23_39() {
    union(23, 39)
}
#[test]
fn delta_23_40() {
    delta(23, 40)
}
#[test]
fn union_23_40() {
    union(23, 40)
}
#[test]
fn delta_23_41() {
    delta(23, 41)
}
#[test]
fn union_23_41() {
    union(23, 41)
}
#[test]
fn delta_23_42() {
    delta(23, 42)
}
#[test]
fn union_23_42() {
    union(23, 42)
}
#[test]
fn delta_23_43() {
    delta(23, 43)
}
#[test]
fn union_23_43() {
    union(23, 43)
}
#[test]
fn delta_23_44() {
    delta(23, 44)
}
#[test]
fn union_23_44() {
    union(23, 44)
}
#[test]
fn delta_23_45() {
    delta(23, 45)
}
#[test]
fn union_23_45() {
    union(23, 45)
}
#[test]
fn delta_23_46() {
    delta(23, 46)
}
#[test]
fn union_23_46() {
    union(23, 46)
}
#[test]
fn delta_23_47() {
    delta(23, 47)
}
#[test]
fn union_23_47() {
    union(23, 47)
}
#[test]
fn delta_23_48() {
    delta(23, 48)
}
#[test]
fn union_23_48() {
    union(23, 48)
}
#[test]
fn delta_23_49() {
    delta(23, 49)
}
#[test]
fn union_23_49() {
    union(23, 49)
}
#[test]
fn delta_23_50() {
    delta(23, 50)
}
#[test]
fn union_23_50() {
    union(23, 50)
}
#[test]
fn delta_23_51() {
    delta(23, 51)
}
#[test]
fn union_23_51() {
    union(23, 51)
}
#[test]
fn delta_23_52() {
    delta(23, 52)
}
#[test]
fn union_23_52() {
    union(23, 52)
}
#[test]
fn delta_23_53() {
    delta(23, 53)
}
#[test]
fn union_23_53() {
    union(23, 53)
}
#[test]
fn delta_23_54() {
    delta(23, 54)
}
#[test]
fn union_23_54() {
    union(23, 54)
}
#[test]
fn delta_23_55() {
    delta(23, 55)
}
#[test]
fn union_23_55() {
    union(23, 55)
}
#[test]
fn delta_23_56() {
    delta(23, 56)
}
#[test]
fn union_23_56() {
    union(23, 56)
}
#[test]
fn delta_23_57() {
    delta(23, 57)
}
#[test]
fn union_23_57() {
    union(23, 57)
}
#[test]
fn delta_23_58() {
    delta(23, 58)
}
#[test]
fn union_23_58() {
    union(23, 58)
}
#[test]
fn delta_23_59() {
    delta(23, 59)
}
#[test]
fn union_23_59() {
    union(23, 59)
}
#[test]
fn delta_23_60() {
    delta(23, 60)
}
#[test]
fn union_23_60() {
    union(23, 60)
}
#[test]
fn delta_23_61() {
    delta(23, 61)
}
#[test]
fn union_23_61() {
    union(23, 61)
}
#[test]
fn delta_23_62() {
    delta(23, 62)
}
#[test]
fn union_23_62() {
    union(23, 62)
}
#[test]
fn delta_23_63() {
    delta(23, 63)
}
#[test]
fn union_23_63() {
    union(23, 63)
}
#[test]
fn delta_24_00() {
    delta(24, 0)
}
#[test]
fn union_24_00() {
    union(24, 0)
}
#[test]
fn delta_24_01() {
    delta(24, 1)
}
#[test]
fn union_24_01() {
    union(24, 1)
}
#[test]
fn delta_24_02() {
    delta(24, 2)
}
#[test]
fn union_24_02() {
    union(24, 2)
}
#[test]
fn delta_24_03() {
    delta(24, 3)
}
#[test]
fn union_24_03() {
    union(24, 3)
}
#[test]
fn delta_24_04() {
    delta(24, 4)
}
#[test]
fn union_24_04() {
    union(24, 4)
}
#[test]
fn delta_24_05() {
    delta(24, 5)
}
#[test]
fn union_24_05() {
    union(24, 5)
}
#[test]
fn delta_24_06() {
    delta(24, 6)
}
#[test]
fn union_24_06() {
    union(24, 6)
}
#[test]
fn delta_24_07() {
    delta(24, 7)
}
#[test]
fn union_24_07() {
    union(24, 7)
}
#[test]
fn delta_24_08() {
    delta(24, 8)
}
#[test]
fn union_24_08() {
    union(24, 8)
}
#[test]
fn delta_24_09() {
    delta(24, 9)
}
#[test]
fn union_24_09() {
    union(24, 9)
}
#[test]
fn delta_24_10() {
    delta(24, 10)
}
#[test]
fn union_24_10() {
    union(24, 10)
}
#[test]
fn delta_24_11() {
    delta(24, 11)
}
#[test]
fn union_24_11() {
    union(24, 11)
}
#[test]
fn delta_24_12() {
    delta(24, 12)
}
#[test]
fn union_24_12() {
    union(24, 12)
}
#[test]
fn delta_24_13() {
    delta(24, 13)
}
#[test]
fn union_24_13() {
    union(24, 13)
}
#[test]
fn delta_24_14() {
    delta(24, 14)
}
#[test]
fn union_24_14() {
    union(24, 14)
}
#[test]
fn delta_24_15() {
    delta(24, 15)
}
#[test]
fn union_24_15() {
    union(24, 15)
}
#[test]
fn delta_24_16() {
    delta(24, 16)
}
#[test]
fn union_24_16() {
    union(24, 16)
}
#[test]
fn delta_24_17() {
    delta(24, 17)
}
#[test]
fn union_24_17() {
    union(24, 17)
}
#[test]
fn delta_24_18() {
    delta(24, 18)
}
#[test]
fn union_24_18() {
    union(24, 18)
}
#[test]
fn delta_24_19() {
    delta(24, 19)
}
#[test]
fn union_24_19() {
    union(24, 19)
}
#[test]
fn delta_24_20() {
    delta(24, 20)
}
#[test]
fn union_24_20() {
    union(24, 20)
}
#[test]
fn delta_24_21() {
    delta(24, 21)
}
#[test]
fn union_24_21() {
    union(24, 21)
}
#[test]
fn delta_24_22() {
    delta(24, 22)
}
#[test]
fn union_24_22() {
    union(24, 22)
}
#[test]
fn delta_24_23() {
    delta(24, 23)
}
#[test]
fn union_24_23() {
    union(24, 23)
}
#[test]
fn delta_24_24() {
    delta(24, 24)
}
#[test]
fn union_24_24() {
    union(24, 24)
}
#[test]
fn delta_24_25() {
    delta(24, 25)
}
#[test]
fn union_24_25() {
    union(24, 25)
}
#[test]
fn delta_24_26() {
    delta(24, 26)
}
#[test]
fn union_24_26() {
    union(24, 26)
}
#[test]
fn delta_24_27() {
    delta(24, 27)
}
#[test]
fn union_24_27() {
    union(24, 27)
}
#[test]
fn delta_24_28() {
    delta(24, 28)
}
#[test]
fn union_24_28() {
    union(24, 28)
}
#[test]
fn delta_24_29() {
    delta(24, 29)
}
#[test]
fn union_24_29() {
    union(24, 29)
}
#[test]
fn delta_24_30() {
    delta(24, 30)
}
#[test]
fn union_24_30() {
    union(24, 30)
}
#[test]
fn delta_24_31() {
    delta(24, 31)
}
#[test]
fn union_24_31() {
    union(24, 31)
}
#[test]
fn delta_24_32() {
    delta(24, 32)
}
#[test]
fn union_24_32() {
    union(24, 32)
}
#[test]
fn delta_24_33() {
    delta(24, 33)
}
#[test]
fn union_24_33() {
    union(24, 33)
}
#[test]
fn delta_24_34() {
    delta(24, 34)
}
#[test]
fn union_24_34() {
    union(24, 34)
}
#[test]
fn delta_24_35() {
    delta(24, 35)
}
#[test]
fn union_24_35() {
    union(24, 35)
}
#[test]
fn delta_24_36() {
    delta(24, 36)
}
#[test]
fn union_24_36() {
    union(24, 36)
}
#[test]
fn delta_24_37() {
    delta(24, 37)
}
#[test]
fn union_24_37() {
    union(24, 37)
}
#[test]
fn delta_24_38() {
    delta(24, 38)
}
#[test]
fn union_24_38() {
    union(24, 38)
}
#[test]
fn delta_24_39() {
    delta(24, 39)
}
#[test]
fn union_24_39() {
    union(24, 39)
}
#[test]
fn delta_24_40() {
    delta(24, 40)
}
#[test]
fn union_24_40() {
    union(24, 40)
}
#[test]
fn delta_24_41() {
    delta(24, 41)
}
#[test]
fn union_24_41() {
    union(24, 41)
}
#[test]
fn delta_24_42() {
    delta(24, 42)
}
#[test]
fn union_24_42() {
    union(24, 42)
}
#[test]
fn delta_24_43() {
    delta(24, 43)
}
#[test]
fn union_24_43() {
    union(24, 43)
}
#[test]
fn delta_24_44() {
    delta(24, 44)
}
#[test]
fn union_24_44() {
    union(24, 44)
}
#[test]
fn delta_24_45() {
    delta(24, 45)
}
#[test]
fn union_24_45() {
    union(24, 45)
}
#[test]
fn delta_24_46() {
    delta(24, 46)
}
#[test]
fn union_24_46() {
    union(24, 46)
}
#[test]
fn delta_24_47() {
    delta(24, 47)
}
#[test]
fn union_24_47() {
    union(24, 47)
}
#[test]
fn delta_24_48() {
    delta(24, 48)
}
#[test]
fn union_24_48() {
    union(24, 48)
}
#[test]
fn delta_24_49() {
    delta(24, 49)
}
#[test]
fn union_24_49() {
    union(24, 49)
}
#[test]
fn delta_24_50() {
    delta(24, 50)
}
#[test]
fn union_24_50() {
    union(24, 50)
}
#[test]
fn delta_24_51() {
    delta(24, 51)
}
#[test]
fn union_24_51() {
    union(24, 51)
}
#[test]
fn delta_24_52() {
    delta(24, 52)
}
#[test]
fn union_24_52() {
    union(24, 52)
}
#[test]
fn delta_24_53() {
    delta(24, 53)
}
#[test]
fn union_24_53() {
    union(24, 53)
}
#[test]
fn delta_24_54() {
    delta(24, 54)
}
#[test]
fn union_24_54() {
    union(24, 54)
}
#[test]
fn delta_24_55() {
    delta(24, 55)
}
#[test]
fn union_24_55() {
    union(24, 55)
}
#[test]
fn delta_24_56() {
    delta(24, 56)
}
#[test]
fn union_24_56() {
    union(24, 56)
}
#[test]
fn delta_24_57() {
    delta(24, 57)
}
#[test]
fn union_24_57() {
    union(24, 57)
}
#[test]
fn delta_24_58() {
    delta(24, 58)
}
#[test]
fn union_24_58() {
    union(24, 58)
}
#[test]
fn delta_24_59() {
    delta(24, 59)
}
#[test]
fn union_24_59() {
    union(24, 59)
}
#[test]
fn delta_24_60() {
    delta(24, 60)
}
#[test]
fn union_24_60() {
    union(24, 60)
}
#[test]
fn delta_24_61() {
    delta(24, 61)
}
#[test]
fn union_24_61() {
    union(24, 61)
}
#[test]
fn delta_24_62() {
    delta(24, 62)
}
#[test]
fn union_24_62() {
    union(24, 62)
}
#[test]
fn delta_24_63() {
    delta(24, 63)
}
#[test]
fn union_24_63() {
    union(24, 63)
}
#[test]
fn delta_25_00() {
    delta(25, 0)
}
#[test]
fn union_25_00() {
    union(25, 0)
}
#[test]
fn delta_25_01() {
    delta(25, 1)
}
#[test]
fn union_25_01() {
    union(25, 1)
}
#[test]
fn delta_25_02() {
    delta(25, 2)
}
#[test]
fn union_25_02() {
    union(25, 2)
}
#[test]
fn delta_25_03() {
    delta(25, 3)
}
#[test]
fn union_25_03() {
    union(25, 3)
}
#[test]
fn delta_25_04() {
    delta(25, 4)
}
#[test]
fn union_25_04() {
    union(25, 4)
}
#[test]
fn delta_25_05() {
    delta(25, 5)
}
#[test]
fn union_25_05() {
    union(25, 5)
}
#[test]
fn delta_25_06() {
    delta(25, 6)
}
#[test]
fn union_25_06() {
    union(25, 6)
}
#[test]
fn delta_25_07() {
    delta(25, 7)
}
#[test]
fn union_25_07() {
    union(25, 7)
}
#[test]
fn delta_25_08() {
    delta(25, 8)
}
#[test]
fn union_25_08() {
    union(25, 8)
}
#[test]
fn delta_25_09() {
    delta(25, 9)
}
#[test]
fn union_25_09() {
    union(25, 9)
}
#[test]
fn delta_25_10() {
    delta(25, 10)
}
#[test]
fn union_25_10() {
    union(25, 10)
}
#[test]
fn delta_25_11() {
    delta(25, 11)
}
#[test]
fn union_25_11() {
    union(25, 11)
}
#[test]
fn delta_25_12() {
    delta(25, 12)
}
#[test]
fn union_25_12() {
    union(25, 12)
}
#[test]
fn delta_25_13() {
    delta(25, 13)
}
#[test]
fn union_25_13() {
    union(25, 13)
}
#[test]
fn delta_25_14() {
    delta(25, 14)
}
#[test]
fn union_25_14() {
    union(25, 14)
}
#[test]
fn delta_25_15() {
    delta(25, 15)
}
#[test]
fn union_25_15() {
    union(25, 15)
}
#[test]
fn delta_25_16() {
    delta(25, 16)
}
#[test]
fn union_25_16() {
    union(25, 16)
}
#[test]
fn delta_25_17() {
    delta(25, 17)
}
#[test]
fn union_25_17() {
    union(25, 17)
}
#[test]
fn delta_25_18() {
    delta(25, 18)
}
#[test]
fn union_25_18() {
    union(25, 18)
}
#[test]
fn delta_25_19() {
    delta(25, 19)
}
#[test]
fn union_25_19() {
    union(25, 19)
}
#[test]
fn delta_25_20() {
    delta(25, 20)
}
#[test]
fn union_25_20() {
    union(25, 20)
}
#[test]
fn delta_25_21() {
    delta(25, 21)
}
#[test]
fn union_25_21() {
    union(25, 21)
}
#[test]
fn delta_25_22() {
    delta(25, 22)
}
#[test]
fn union_25_22() {
    union(25, 22)
}
#[test]
fn delta_25_23() {
    delta(25, 23)
}
#[test]
fn union_25_23() {
    union(25, 23)
}
#[test]
fn delta_25_24() {
    delta(25, 24)
}
#[test]
fn union_25_24() {
    union(25, 24)
}
#[test]
fn delta_25_25() {
    delta(25, 25)
}
#[test]
fn union_25_25() {
    union(25, 25)
}
#[test]
fn delta_25_26() {
    delta(25, 26)
}
#[test]
fn union_25_26() {
    union(25, 26)
}
#[test]
fn delta_25_27() {
    delta(25, 27)
}
#[test]
fn union_25_27() {
    union(25, 27)
}
#[test]
fn delta_25_28() {
    delta(25, 28)
}
#[test]
fn union_25_28() {
    union(25, 28)
}
#[test]
fn delta_25_29() {
    delta(25, 29)
}
#[test]
fn union_25_29() {
    union(25, 29)
}
#[test]
fn delta_25_30() {
    delta(25, 30)
}
#[test]
fn union_25_30() {
    union(25, 30)
}
#[test]
fn delta_25_31() {
    delta(25, 31)
}
#[test]
fn union_25_31() {
    union(25, 31)
}
#[test]
fn delta_25_32() {
    delta(25, 32)
}
#[test]
fn union_25_32() {
    union(25, 32)
}
#[test]
fn delta_25_33() {
    delta(25, 33)
}
#[test]
fn union_25_33() {
    union(25, 33)
}
#[test]
fn delta_25_34() {
    delta(25, 34)
}
#[test]
fn union_25_34() {
    union(25, 34)
}
#[test]
fn delta_25_35() {
    delta(25, 35)
}
#[test]
fn union_25_35() {
    union(25, 35)
}
#[test]
fn delta_25_36() {
    delta(25, 36)
}
#[test]
fn union_25_36() {
    union(25, 36)
}
#[test]
fn delta_25_37() {
    delta(25, 37)
}
#[test]
fn union_25_37() {
    union(25, 37)
}
#[test]
fn delta_25_38() {
    delta(25, 38)
}
#[test]
fn union_25_38() {
    union(25, 38)
}
#[test]
fn delta_25_39() {
    delta(25, 39)
}
#[test]
fn union_25_39() {
    union(25, 39)
}
#[test]
fn delta_25_40() {
    delta(25, 40)
}
#[test]
fn union_25_40() {
    union(25, 40)
}
#[test]
fn delta_25_41() {
    delta(25, 41)
}
#[test]
fn union_25_41() {
    union(25, 41)
}
#[test]
fn delta_25_42() {
    delta(25, 42)
}
#[test]
fn union_25_42() {
    union(25, 42)
}
#[test]
fn delta_25_43() {
    delta(25, 43)
}
#[test]
fn union_25_43() {
    union(25, 43)
}
#[test]
fn delta_25_44() {
    delta(25, 44)
}
#[test]
fn union_25_44() {
    union(25, 44)
}
#[test]
fn delta_25_45() {
    delta(25, 45)
}
#[test]
fn union_25_45() {
    union(25, 45)
}
#[test]
fn delta_25_46() {
    delta(25, 46)
}
#[test]
fn union_25_46() {
    union(25, 46)
}
#[test]
fn delta_25_47() {
    delta(25, 47)
}
#[test]
fn union_25_47() {
    union(25, 47)
}
#[test]
fn delta_25_48() {
    delta(25, 48)
}
#[test]
fn union_25_48() {
    union(25, 48)
}
#[test]
fn delta_25_49() {
    delta(25, 49)
}
#[test]
fn union_25_49() {
    union(25, 49)
}
#[test]
fn delta_25_50() {
    delta(25, 50)
}
#[test]
fn union_25_50() {
    union(25, 50)
}
#[test]
fn delta_25_51() {
    delta(25, 51)
}
#[test]
fn union_25_51() {
    union(25, 51)
}
#[test]
fn delta_25_52() {
    delta(25, 52)
}
#[test]
fn union_25_52() {
    union(25, 52)
}
#[test]
fn delta_25_53() {
    delta(25, 53)
}
#[test]
fn union_25_53() {
    union(25, 53)
}
#[test]
fn delta_25_54() {
    delta(25, 54)
}
#[test]
fn union_25_54() {
    union(25, 54)
}
#[test]
fn delta_25_55() {
    delta(25, 55)
}
#[test]
fn union_25_55() {
    union(25, 55)
}
#[test]
fn delta_25_56() {
    delta(25, 56)
}
#[test]
fn union_25_56() {
    union(25, 56)
}
#[test]
fn delta_25_57() {
    delta(25, 57)
}
#[test]
fn union_25_57() {
    union(25, 57)
}
#[test]
fn delta_25_58() {
    delta(25, 58)
}
#[test]
fn union_25_58() {
    union(25, 58)
}
#[test]
fn delta_25_59() {
    delta(25, 59)
}
#[test]
fn union_25_59() {
    union(25, 59)
}
#[test]
fn delta_25_60() {
    delta(25, 60)
}
#[test]
fn union_25_60() {
    union(25, 60)
}
#[test]
fn delta_25_61() {
    delta(25, 61)
}
#[test]
fn union_25_61() {
    union(25, 61)
}
#[test]
fn delta_25_62() {
    delta(25, 62)
}
#[test]
fn union_25_62() {
    union(25, 62)
}
#[test]
fn delta_25_63() {
    delta(25, 63)
}
#[test]
fn union_25_63() {
    union(25, 63)
}
#[test]
fn delta_26_00() {
    delta(26, 0)
}
#[test]
fn union_26_00() {
    union(26, 0)
}
#[test]
fn delta_26_01() {
    delta(26, 1)
}
#[test]
fn union_26_01() {
    union(26, 1)
}
#[test]
fn delta_26_02() {
    delta(26, 2)
}
#[test]
fn union_26_02() {
    union(26, 2)
}
#[test]
fn delta_26_03() {
    delta(26, 3)
}
#[test]
fn union_26_03() {
    union(26, 3)
}
#[test]
fn delta_26_04() {
    delta(26, 4)
}
#[test]
fn union_26_04() {
    union(26, 4)
}
#[test]
fn delta_26_05() {
    delta(26, 5)
}
#[test]
fn union_26_05() {
    union(26, 5)
}
#[test]
fn delta_26_06() {
    delta(26, 6)
}
#[test]
fn union_26_06() {
    union(26, 6)
}
#[test]
fn delta_26_07() {
    delta(26, 7)
}
#[test]
fn union_26_07() {
    union(26, 7)
}
#[test]
fn delta_26_08() {
    delta(26, 8)
}
#[test]
fn union_26_08() {
    union(26, 8)
}
#[test]
fn delta_26_09() {
    delta(26, 9)
}
#[test]
fn union_26_09() {
    union(26, 9)
}
#[test]
fn delta_26_10() {
    delta(26, 10)
}
#[test]
fn union_26_10() {
    union(26, 10)
}
#[test]
fn delta_26_11() {
    delta(26, 11)
}
#[test]
fn union_26_11() {
    union(26, 11)
}
#[test]
fn delta_26_12() {
    delta(26, 12)
}
#[test]
fn union_26_12() {
    union(26, 12)
}
#[test]
fn delta_26_13() {
    delta(26, 13)
}
#[test]
fn union_26_13() {
    union(26, 13)
}
#[test]
fn delta_26_14() {
    delta(26, 14)
}
#[test]
fn union_26_14() {
    union(26, 14)
}
#[test]
fn delta_26_15() {
    delta(26, 15)
}
#[test]
fn union_26_15() {
    union(26, 15)
}
#[test]
fn delta_26_16() {
    delta(26, 16)
}
#[test]
fn union_26_16() {
    union(26, 16)
}
#[test]
fn delta_26_17() {
    delta(26, 17)
}
#[test]
fn union_26_17() {
    union(26, 17)
}
#[test]
fn delta_26_18() {
    delta(26, 18)
}
#[test]
fn union_26_18() {
    union(26, 18)
}
#[test]
fn delta_26_19() {
    delta(26, 19)
}
#[test]
fn union_26_19() {
    union(26, 19)
}
#[test]
fn delta_26_20() {
    delta(26, 20)
}
#[test]
fn union_26_20() {
    union(26, 20)
}
#[test]
fn delta_26_21() {
    delta(26, 21)
}
#[test]
fn union_26_21() {
    union(26, 21)
}
#[test]
fn delta_26_22() {
    delta(26, 22)
}
#[test]
fn union_26_22() {
    union(26, 22)
}
#[test]
fn delta_26_23() {
    delta(26, 23)
}
#[test]
fn union_26_23() {
    union(26, 23)
}
#[test]
fn delta_26_24() {
    delta(26, 24)
}
#[test]
fn union_26_24() {
    union(26, 24)
}
#[test]
fn delta_26_25() {
    delta(26, 25)
}
#[test]
fn union_26_25() {
    union(26, 25)
}
#[test]
fn delta_26_26() {
    delta(26, 26)
}
#[test]
fn union_26_26() {
    union(26, 26)
}
#[test]
fn delta_26_27() {
    delta(26, 27)
}
#[test]
fn union_26_27() {
    union(26, 27)
}
#[test]
fn delta_26_28() {
    delta(26, 28)
}
#[test]
fn union_26_28() {
    union(26, 28)
}
#[test]
fn delta_26_29() {
    delta(26, 29)
}
#[test]
fn union_26_29() {
    union(26, 29)
}
#[test]
fn delta_26_30() {
    delta(26, 30)
}
#[test]
fn union_26_30() {
    union(26, 30)
}
#[test]
fn delta_26_31() {
    delta(26, 31)
}
#[test]
fn union_26_31() {
    union(26, 31)
}
#[test]
fn delta_26_32() {
    delta(26, 32)
}
#[test]
fn union_26_32() {
    union(26, 32)
}
#[test]
fn delta_26_33() {
    delta(26, 33)
}
#[test]
fn union_26_33() {
    union(26, 33)
}
#[test]
fn delta_26_34() {
    delta(26, 34)
}
#[test]
fn union_26_34() {
    union(26, 34)
}
#[test]
fn delta_26_35() {
    delta(26, 35)
}
#[test]
fn union_26_35() {
    union(26, 35)
}
#[test]
fn delta_26_36() {
    delta(26, 36)
}
#[test]
fn union_26_36() {
    union(26, 36)
}
#[test]
fn delta_26_37() {
    delta(26, 37)
}
#[test]
fn union_26_37() {
    union(26, 37)
}
#[test]
fn delta_26_38() {
    delta(26, 38)
}
#[test]
fn union_26_38() {
    union(26, 38)
}
#[test]
fn delta_26_39() {
    delta(26, 39)
}
#[test]
fn union_26_39() {
    union(26, 39)
}
#[test]
fn delta_26_40() {
    delta(26, 40)
}
#[test]
fn union_26_40() {
    union(26, 40)
}
#[test]
fn delta_26_41() {
    delta(26, 41)
}
#[test]
fn union_26_41() {
    union(26, 41)
}
#[test]
fn delta_26_42() {
    delta(26, 42)
}
#[test]
fn union_26_42() {
    union(26, 42)
}
#[test]
fn delta_26_43() {
    delta(26, 43)
}
#[test]
fn union_26_43() {
    union(26, 43)
}
#[test]
fn delta_26_44() {
    delta(26, 44)
}
#[test]
fn union_26_44() {
    union(26, 44)
}
#[test]
fn delta_26_45() {
    delta(26, 45)
}
#[test]
fn union_26_45() {
    union(26, 45)
}
#[test]
fn delta_26_46() {
    delta(26, 46)
}
#[test]
fn union_26_46() {
    union(26, 46)
}
#[test]
fn delta_26_47() {
    delta(26, 47)
}
#[test]
fn union_26_47() {
    union(26, 47)
}
#[test]
fn delta_26_48() {
    delta(26, 48)
}
#[test]
fn union_26_48() {
    union(26, 48)
}
#[test]
fn delta_26_49() {
    delta(26, 49)
}
#[test]
fn union_26_49() {
    union(26, 49)
}
#[test]
fn delta_26_50() {
    delta(26, 50)
}
#[test]
fn union_26_50() {
    union(26, 50)
}
#[test]
fn delta_26_51() {
    delta(26, 51)
}
#[test]
fn union_26_51() {
    union(26, 51)
}
#[test]
fn delta_26_52() {
    delta(26, 52)
}
#[test]
fn union_26_52() {
    union(26, 52)
}
#[test]
fn delta_26_53() {
    delta(26, 53)
}
#[test]
fn union_26_53() {
    union(26, 53)
}
#[test]
fn delta_26_54() {
    delta(26, 54)
}
#[test]
fn union_26_54() {
    union(26, 54)
}
#[test]
fn delta_26_55() {
    delta(26, 55)
}
#[test]
fn union_26_55() {
    union(26, 55)
}
#[test]
fn delta_26_56() {
    delta(26, 56)
}
#[test]
fn union_26_56() {
    union(26, 56)
}
#[test]
fn delta_26_57() {
    delta(26, 57)
}
#[test]
fn union_26_57() {
    union(26, 57)
}
#[test]
fn delta_26_58() {
    delta(26, 58)
}
#[test]
fn union_26_58() {
    union(26, 58)
}
#[test]
fn delta_26_59() {
    delta(26, 59)
}
#[test]
fn union_26_59() {
    union(26, 59)
}
#[test]
fn delta_26_60() {
    delta(26, 60)
}
#[test]
fn union_26_60() {
    union(26, 60)
}
#[test]
fn delta_26_61() {
    delta(26, 61)
}
#[test]
fn union_26_61() {
    union(26, 61)
}
#[test]
fn delta_26_62() {
    delta(26, 62)
}
#[test]
fn union_26_62() {
    union(26, 62)
}
#[test]
fn delta_26_63() {
    delta(26, 63)
}
#[test]
fn union_26_63() {
    union(26, 63)
}
#[test]
fn delta_27_00() {
    delta(27, 0)
}
#[test]
fn union_27_00() {
    union(27, 0)
}
#[test]
fn delta_27_01() {
    delta(27, 1)
}
#[test]
fn union_27_01() {
    union(27, 1)
}
#[test]
fn delta_27_02() {
    delta(27, 2)
}
#[test]
fn union_27_02() {
    union(27, 2)
}
#[test]
fn delta_27_03() {
    delta(27, 3)
}
#[test]
fn union_27_03() {
    union(27, 3)
}
#[test]
fn delta_27_04() {
    delta(27, 4)
}
#[test]
fn union_27_04() {
    union(27, 4)
}
#[test]
fn delta_27_05() {
    delta(27, 5)
}
#[test]
fn union_27_05() {
    union(27, 5)
}
#[test]
fn delta_27_06() {
    delta(27, 6)
}
#[test]
fn union_27_06() {
    union(27, 6)
}
#[test]
fn delta_27_07() {
    delta(27, 7)
}
#[test]
fn union_27_07() {
    union(27, 7)
}
#[test]
fn delta_27_08() {
    delta(27, 8)
}
#[test]
fn union_27_08() {
    union(27, 8)
}
#[test]
fn delta_27_09() {
    delta(27, 9)
}
#[test]
fn union_27_09() {
    union(27, 9)
}
#[test]
fn delta_27_10() {
    delta(27, 10)
}
#[test]
fn union_27_10() {
    union(27, 10)
}
#[test]
fn delta_27_11() {
    delta(27, 11)
}
#[test]
fn union_27_11() {
    union(27, 11)
}
#[test]
fn delta_27_12() {
    delta(27, 12)
}
#[test]
fn union_27_12() {
    union(27, 12)
}
#[test]
fn delta_27_13() {
    delta(27, 13)
}
#[test]
fn union_27_13() {
    union(27, 13)
}
#[test]
fn delta_27_14() {
    delta(27, 14)
}
#[test]
fn union_27_14() {
    union(27, 14)
}
#[test]
fn delta_27_15() {
    delta(27, 15)
}
#[test]
fn union_27_15() {
    union(27, 15)
}
#[test]
fn delta_27_16() {
    delta(27, 16)
}
#[test]
fn union_27_16() {
    union(27, 16)
}
#[test]
fn delta_27_17() {
    delta(27, 17)
}
#[test]
fn union_27_17() {
    union(27, 17)
}
#[test]
fn delta_27_18() {
    delta(27, 18)
}
#[test]
fn union_27_18() {
    union(27, 18)
}
#[test]
fn delta_27_19() {
    delta(27, 19)
}
#[test]
fn union_27_19() {
    union(27, 19)
}
#[test]
fn delta_27_20() {
    delta(27, 20)
}
#[test]
fn union_27_20() {
    union(27, 20)
}
#[test]
fn delta_27_21() {
    delta(27, 21)
}
#[test]
fn union_27_21() {
    union(27, 21)
}
#[test]
fn delta_27_22() {
    delta(27, 22)
}
#[test]
fn union_27_22() {
    union(27, 22)
}
#[test]
fn delta_27_23() {
    delta(27, 23)
}
#[test]
fn union_27_23() {
    union(27, 23)
}
#[test]
fn delta_27_24() {
    delta(27, 24)
}
#[test]
fn union_27_24() {
    union(27, 24)
}
#[test]
fn delta_27_25() {
    delta(27, 25)
}
#[test]
fn union_27_25() {
    union(27, 25)
}
#[test]
fn delta_27_26() {
    delta(27, 26)
}
#[test]
fn union_27_26() {
    union(27, 26)
}
#[test]
fn delta_27_27() {
    delta(27, 27)
}
#[test]
fn union_27_27() {
    union(27, 27)
}
#[test]
fn delta_27_28() {
    delta(27, 28)
}
#[test]
fn union_27_28() {
    union(27, 28)
}
#[test]
fn delta_27_29() {
    delta(27, 29)
}
#[test]
fn union_27_29() {
    union(27, 29)
}
#[test]
fn delta_27_30() {
    delta(27, 30)
}
#[test]
fn union_27_30() {
    union(27, 30)
}
#[test]
fn delta_27_31() {
    delta(27, 31)
}
#[test]
fn union_27_31() {
    union(27, 31)
}
#[test]
fn delta_27_32() {
    delta(27, 32)
}
#[test]
fn union_27_32() {
    union(27, 32)
}
#[test]
fn delta_27_33() {
    delta(27, 33)
}
#[test]
fn union_27_33() {
    union(27, 33)
}
#[test]
fn delta_27_34() {
    delta(27, 34)
}
#[test]
fn union_27_34() {
    union(27, 34)
}
#[test]
fn delta_27_35() {
    delta(27, 35)
}
#[test]
fn union_27_35() {
    union(27, 35)
}
#[test]
fn delta_27_36() {
    delta(27, 36)
}
#[test]
fn union_27_36() {
    union(27, 36)
}
#[test]
fn delta_27_37() {
    delta(27, 37)
}
#[test]
fn union_27_37() {
    union(27, 37)
}
#[test]
fn delta_27_38() {
    delta(27, 38)
}
#[test]
fn union_27_38() {
    union(27, 38)
}
#[test]
fn delta_27_39() {
    delta(27, 39)
}
#[test]
fn union_27_39() {
    union(27, 39)
}
#[test]
fn delta_27_40() {
    delta(27, 40)
}
#[test]
fn union_27_40() {
    union(27, 40)
}
#[test]
fn delta_27_41() {
    delta(27, 41)
}
#[test]
fn union_27_41() {
    union(27, 41)
}
#[test]
fn delta_27_42() {
    delta(27, 42)
}
#[test]
fn union_27_42() {
    union(27, 42)
}
#[test]
fn delta_27_43() {
    delta(27, 43)
}
#[test]
fn union_27_43() {
    union(27, 43)
}
#[test]
fn delta_27_44() {
    delta(27, 44)
}
#[test]
fn union_27_44() {
    union(27, 44)
}
#[test]
fn delta_27_45() {
    delta(27, 45)
}
#[test]
fn union_27_45() {
    union(27, 45)
}
#[test]
fn delta_27_46() {
    delta(27, 46)
}
#[test]
fn union_27_46() {
    union(27, 46)
}
#[test]
fn delta_27_47() {
    delta(27, 47)
}
#[test]
fn union_27_47() {
    union(27, 47)
}
#[test]
fn delta_27_48() {
    delta(27, 48)
}
#[test]
fn union_27_48() {
    union(27, 48)
}
#[test]
fn delta_27_49() {
    delta(27, 49)
}
#[test]
fn union_27_49() {
    union(27, 49)
}
#[test]
fn delta_27_50() {
    delta(27, 50)
}
#[test]
fn union_27_50() {
    union(27, 50)
}
#[test]
fn delta_27_51() {
    delta(27, 51)
}
#[test]
fn union_27_51() {
    union(27, 51)
}
#[test]
fn delta_27_52() {
    delta(27, 52)
}
#[test]
fn union_27_52() {
    union(27, 52)
}
#[test]
fn delta_27_53() {
    delta(27, 53)
}
#[test]
fn union_27_53() {
    union(27, 53)
}
#[test]
fn delta_27_54() {
    delta(27, 54)
}
#[test]
fn union_27_54() {
    union(27, 54)
}
#[test]
fn delta_27_55() {
    delta(27, 55)
}
#[test]
fn union_27_55() {
    union(27, 55)
}
#[test]
fn delta_27_56() {
    delta(27, 56)
}
#[test]
fn union_27_56() {
    union(27, 56)
}
#[test]
fn delta_27_57() {
    delta(27, 57)
}
#[test]
fn union_27_57() {
    union(27, 57)
}
#[test]
fn delta_27_58() {
    delta(27, 58)
}
#[test]
fn union_27_58() {
    union(27, 58)
}
#[test]
fn delta_27_59() {
    delta(27, 59)
}
#[test]
fn union_27_59() {
    union(27, 59)
}
#[test]
fn delta_27_60() {
    delta(27, 60)
}
#[test]
fn union_27_60() {
    union(27, 60)
}
#[test]
fn delta_27_61() {
    delta(27, 61)
}
#[test]
fn union_27_61() {
    union(27, 61)
}
#[test]
fn delta_27_62() {
    delta(27, 62)
}
#[test]
fn union_27_62() {
    union(27, 62)
}
#[test]
fn delta_27_63() {
    delta(27, 63)
}
#[test]
fn union_27_63() {
    union(27, 63)
}
#[test]
fn delta_28_00() {
    delta(28, 0)
}
#[test]
fn union_28_00() {
    union(28, 0)
}
#[test]
fn delta_28_01() {
    delta(28, 1)
}
#[test]
fn union_28_01() {
    union(28, 1)
}
#[test]
fn delta_28_02() {
    delta(28, 2)
}
#[test]
fn union_28_02() {
    union(28, 2)
}
#[test]
fn delta_28_03() {
    delta(28, 3)
}
#[test]
fn union_28_03() {
    union(28, 3)
}
#[test]
fn delta_28_04() {
    delta(28, 4)
}
#[test]
fn union_28_04() {
    union(28, 4)
}
#[test]
fn delta_28_05() {
    delta(28, 5)
}
#[test]
fn union_28_05() {
    union(28, 5)
}
#[test]
fn delta_28_06() {
    delta(28, 6)
}
#[test]
fn union_28_06() {
    union(28, 6)
}
#[test]
fn delta_28_07() {
    delta(28, 7)
}
#[test]
fn union_28_07() {
    union(28, 7)
}
#[test]
fn delta_28_08() {
    delta(28, 8)
}
#[test]
fn union_28_08() {
    union(28, 8)
}
#[test]
fn delta_28_09() {
    delta(28, 9)
}
#[test]
fn union_28_09() {
    union(28, 9)
}
#[test]
fn delta_28_10() {
    delta(28, 10)
}
#[test]
fn union_28_10() {
    union(28, 10)
}
#[test]
fn delta_28_11() {
    delta(28, 11)
}
#[test]
fn union_28_11() {
    union(28, 11)
}
#[test]
fn delta_28_12() {
    delta(28, 12)
}
#[test]
fn union_28_12() {
    union(28, 12)
}
#[test]
fn delta_28_13() {
    delta(28, 13)
}
#[test]
fn union_28_13() {
    union(28, 13)
}
#[test]
fn delta_28_14() {
    delta(28, 14)
}
#[test]
fn union_28_14() {
    union(28, 14)
}
#[test]
fn delta_28_15() {
    delta(28, 15)
}
#[test]
fn union_28_15() {
    union(28, 15)
}
#[test]
fn delta_28_16() {
    delta(28, 16)
}
#[test]
fn union_28_16() {
    union(28, 16)
}
#[test]
fn delta_28_17() {
    delta(28, 17)
}
#[test]
fn union_28_17() {
    union(28, 17)
}
#[test]
fn delta_28_18() {
    delta(28, 18)
}
#[test]
fn union_28_18() {
    union(28, 18)
}
#[test]
fn delta_28_19() {
    delta(28, 19)
}
#[test]
fn union_28_19() {
    union(28, 19)
}
#[test]
fn delta_28_20() {
    delta(28, 20)
}
#[test]
fn union_28_20() {
    union(28, 20)
}
#[test]
fn delta_28_21() {
    delta(28, 21)
}
#[test]
fn union_28_21() {
    union(28, 21)
}
#[test]
fn delta_28_22() {
    delta(28, 22)
}
#[test]
fn union_28_22() {
    union(28, 22)
}
#[test]
fn delta_28_23() {
    delta(28, 23)
}
#[test]
fn union_28_23() {
    union(28, 23)
}
#[test]
fn delta_28_24() {
    delta(28, 24)
}
#[test]
fn union_28_24() {
    union(28, 24)
}
#[test]
fn delta_28_25() {
    delta(28, 25)
}
#[test]
fn union_28_25() {
    union(28, 25)
}
#[test]
fn delta_28_26() {
    delta(28, 26)
}
#[test]
fn union_28_26() {
    union(28, 26)
}
#[test]
fn delta_28_27() {
    delta(28, 27)
}
#[test]
fn union_28_27() {
    union(28, 27)
}
#[test]
fn delta_28_28() {
    delta(28, 28)
}
#[test]
fn union_28_28() {
    union(28, 28)
}
#[test]
fn delta_28_29() {
    delta(28, 29)
}
#[test]
fn union_28_29() {
    union(28, 29)
}
#[test]
fn delta_28_30() {
    delta(28, 30)
}
#[test]
fn union_28_30() {
    union(28, 30)
}
#[test]
fn delta_28_31() {
    delta(28, 31)
}
#[test]
fn union_28_31() {
    union(28, 31)
}
#[test]
fn delta_28_32() {
    delta(28, 32)
}
#[test]
fn union_28_32() {
    union(28, 32)
}
#[test]
fn delta_28_33() {
    delta(28, 33)
}
#[test]
fn union_28_33() {
    union(28, 33)
}
#[test]
fn delta_28_34() {
    delta(28, 34)
}
#[test]
fn union_28_34() {
    union(28, 34)
}
#[test]
fn delta_28_35() {
    delta(28, 35)
}
#[test]
fn union_28_35() {
    union(28, 35)
}
#[test]
fn delta_28_36() {
    delta(28, 36)
}
#[test]
fn union_28_36() {
    union(28, 36)
}
#[test]
fn delta_28_37() {
    delta(28, 37)
}
#[test]
fn union_28_37() {
    union(28, 37)
}
#[test]
fn delta_28_38() {
    delta(28, 38)
}
#[test]
fn union_28_38() {
    union(28, 38)
}
#[test]
fn delta_28_39() {
    delta(28, 39)
}
#[test]
fn union_28_39() {
    union(28, 39)
}
#[test]
fn delta_28_40() {
    delta(28, 40)
}
#[test]
fn union_28_40() {
    union(28, 40)
}
#[test]
fn delta_28_41() {
    delta(28, 41)
}
#[test]
fn union_28_41() {
    union(28, 41)
}
#[test]
fn delta_28_42() {
    delta(28, 42)
}
#[test]
fn union_28_42() {
    union(28, 42)
}
#[test]
fn delta_28_43() {
    delta(28, 43)
}
#[test]
fn union_28_43() {
    union(28, 43)
}
#[test]
fn delta_28_44() {
    delta(28, 44)
}
#[test]
fn union_28_44() {
    union(28, 44)
}
#[test]
fn delta_28_45() {
    delta(28, 45)
}
#[test]
fn union_28_45() {
    union(28, 45)
}
#[test]
fn delta_28_46() {
    delta(28, 46)
}
#[test]
fn union_28_46() {
    union(28, 46)
}
#[test]
fn delta_28_47() {
    delta(28, 47)
}
#[test]
fn union_28_47() {
    union(28, 47)
}
#[test]
fn delta_28_48() {
    delta(28, 48)
}
#[test]
fn union_28_48() {
    union(28, 48)
}
#[test]
fn delta_28_49() {
    delta(28, 49)
}
#[test]
fn union_28_49() {
    union(28, 49)
}
#[test]
fn delta_28_50() {
    delta(28, 50)
}
#[test]
fn union_28_50() {
    union(28, 50)
}
#[test]
fn delta_28_51() {
    delta(28, 51)
}
#[test]
fn union_28_51() {
    union(28, 51)
}
#[test]
fn delta_28_52() {
    delta(28, 52)
}
#[test]
fn union_28_52() {
    union(28, 52)
}
#[test]
fn delta_28_53() {
    delta(28, 53)
}
#[test]
fn union_28_53() {
    union(28, 53)
}
#[test]
fn delta_28_54() {
    delta(28, 54)
}
#[test]
fn union_28_54() {
    union(28, 54)
}
#[test]
fn delta_28_55() {
    delta(28, 55)
}
#[test]
fn union_28_55() {
    union(28, 55)
}
#[test]
fn delta_28_56() {
    delta(28, 56)
}
#[test]
fn union_28_56() {
    union(28, 56)
}
#[test]
fn delta_28_57() {
    delta(28, 57)
}
#[test]
fn union_28_57() {
    union(28, 57)
}
#[test]
fn delta_28_58() {
    delta(28, 58)
}
#[test]
fn union_28_58() {
    union(28, 58)
}
#[test]
fn delta_28_59() {
    delta(28, 59)
}
#[test]
fn union_28_59() {
    union(28, 59)
}
#[test]
fn delta_28_60() {
    delta(28, 60)
}
#[test]
fn union_28_60() {
    union(28, 60)
}
#[test]
fn delta_28_61() {
    delta(28, 61)
}
#[test]
fn union_28_61() {
    union(28, 61)
}
#[test]
fn delta_28_62() {
    delta(28, 62)
}
#[test]
fn union_28_62() {
    union(28, 62)
}
#[test]
fn delta_28_63() {
    delta(28, 63)
}
#[test]
fn union_28_63() {
    union(28, 63)
}
#[test]
fn delta_29_00() {
    delta(29, 0)
}
#[test]
fn union_29_00() {
    union(29, 0)
}
#[test]
fn delta_29_01() {
    delta(29, 1)
}
#[test]
fn union_29_01() {
    union(29, 1)
}
#[test]
fn delta_29_02() {
    delta(29, 2)
}
#[test]
fn union_29_02() {
    union(29, 2)
}
#[test]
fn delta_29_03() {
    delta(29, 3)
}
#[test]
fn union_29_03() {
    union(29, 3)
}
#[test]
fn delta_29_04() {
    delta(29, 4)
}
#[test]
fn union_29_04() {
    union(29, 4)
}
#[test]
fn delta_29_05() {
    delta(29, 5)
}
#[test]
fn union_29_05() {
    union(29, 5)
}
#[test]
fn delta_29_06() {
    delta(29, 6)
}
#[test]
fn union_29_06() {
    union(29, 6)
}
#[test]
fn delta_29_07() {
    delta(29, 7)
}
#[test]
fn union_29_07() {
    union(29, 7)
}
#[test]
fn delta_29_08() {
    delta(29, 8)
}
#[test]
fn union_29_08() {
    union(29, 8)
}
#[test]
fn delta_29_09() {
    delta(29, 9)
}
#[test]
fn union_29_09() {
    union(29, 9)
}
#[test]
fn delta_29_10() {
    delta(29, 10)
}
#[test]
fn union_29_10() {
    union(29, 10)
}
#[test]
fn delta_29_11() {
    delta(29, 11)
}
#[test]
fn union_29_11() {
    union(29, 11)
}
#[test]
fn delta_29_12() {
    delta(29, 12)
}
#[test]
fn union_29_12() {
    union(29, 12)
}
#[test]
fn delta_29_13() {
    delta(29, 13)
}
#[test]
fn union_29_13() {
    union(29, 13)
}
#[test]
fn delta_29_14() {
    delta(29, 14)
}
#[test]
fn union_29_14() {
    union(29, 14)
}
#[test]
fn delta_29_15() {
    delta(29, 15)
}
#[test]
fn union_29_15() {
    union(29, 15)
}
#[test]
fn delta_29_16() {
    delta(29, 16)
}
#[test]
fn union_29_16() {
    union(29, 16)
}
#[test]
fn delta_29_17() {
    delta(29, 17)
}
#[test]
fn union_29_17() {
    union(29, 17)
}
#[test]
fn delta_29_18() {
    delta(29, 18)
}
#[test]
fn union_29_18() {
    union(29, 18)
}
#[test]
fn delta_29_19() {
    delta(29, 19)
}
#[test]
fn union_29_19() {
    union(29, 19)
}
#[test]
fn delta_29_20() {
    delta(29, 20)
}
#[test]
fn union_29_20() {
    union(29, 20)
}
#[test]
fn delta_29_21() {
    delta(29, 21)
}
#[test]
fn union_29_21() {
    union(29, 21)
}
#[test]
fn delta_29_22() {
    delta(29, 22)
}
#[test]
fn union_29_22() {
    union(29, 22)
}
#[test]
fn delta_29_23() {
    delta(29, 23)
}
#[test]
fn union_29_23() {
    union(29, 23)
}
#[test]
fn delta_29_24() {
    delta(29, 24)
}
#[test]
fn union_29_24() {
    union(29, 24)
}
#[test]
fn delta_29_25() {
    delta(29, 25)
}
#[test]
fn union_29_25() {
    union(29, 25)
}
#[test]
fn delta_29_26() {
    delta(29, 26)
}
#[test]
fn union_29_26() {
    union(29, 26)
}
#[test]
fn delta_29_27() {
    delta(29, 27)
}
#[test]
fn union_29_27() {
    union(29, 27)
}
#[test]
fn delta_29_28() {
    delta(29, 28)
}
#[test]
fn union_29_28() {
    union(29, 28)
}
#[test]
fn delta_29_29() {
    delta(29, 29)
}
#[test]
fn union_29_29() {
    union(29, 29)
}
#[test]
fn delta_29_30() {
    delta(29, 30)
}
#[test]
fn union_29_30() {
    union(29, 30)
}
#[test]
fn delta_29_31() {
    delta(29, 31)
}
#[test]
fn union_29_31() {
    union(29, 31)
}
#[test]
fn delta_29_32() {
    delta(29, 32)
}
#[test]
fn union_29_32() {
    union(29, 32)
}
#[test]
fn delta_29_33() {
    delta(29, 33)
}
#[test]
fn union_29_33() {
    union(29, 33)
}
#[test]
fn delta_29_34() {
    delta(29, 34)
}
#[test]
fn union_29_34() {
    union(29, 34)
}
#[test]
fn delta_29_35() {
    delta(29, 35)
}
#[test]
fn union_29_35() {
    union(29, 35)
}
#[test]
fn delta_29_36() {
    delta(29, 36)
}
#[test]
fn union_29_36() {
    union(29, 36)
}
#[test]
fn delta_29_37() {
    delta(29, 37)
}
#[test]
fn union_29_37() {
    union(29, 37)
}
#[test]
fn delta_29_38() {
    delta(29, 38)
}
#[test]
fn union_29_38() {
    union(29, 38)
}
#[test]
fn delta_29_39() {
    delta(29, 39)
}
#[test]
fn union_29_39() {
    union(29, 39)
}
#[test]
fn delta_29_40() {
    delta(29, 40)
}
#[test]
fn union_29_40() {
    union(29, 40)
}
#[test]
fn delta_29_41() {
    delta(29, 41)
}
#[test]
fn union_29_41() {
    union(29, 41)
}
#[test]
fn delta_29_42() {
    delta(29, 42)
}
#[test]
fn union_29_42() {
    union(29, 42)
}
#[test]
fn delta_29_43() {
    delta(29, 43)
}
#[test]
fn union_29_43() {
    union(29, 43)
}
#[test]
fn delta_29_44() {
    delta(29, 44)
}
#[test]
fn union_29_44() {
    union(29, 44)
}
#[test]
fn delta_29_45() {
    delta(29, 45)
}
#[test]
fn union_29_45() {
    union(29, 45)
}
#[test]
fn delta_29_46() {
    delta(29, 46)
}
#[test]
fn union_29_46() {
    union(29, 46)
}
#[test]
fn delta_29_47() {
    delta(29, 47)
}
#[test]
fn union_29_47() {
    union(29, 47)
}
#[test]
fn delta_29_48() {
    delta(29, 48)
}
#[test]
fn union_29_48() {
    union(29, 48)
}
#[test]
fn delta_29_49() {
    delta(29, 49)
}
#[test]
fn union_29_49() {
    union(29, 49)
}
#[test]
fn delta_29_50() {
    delta(29, 50)
}
#[test]
fn union_29_50() {
    union(29, 50)
}
#[test]
fn delta_29_51() {
    delta(29, 51)
}
#[test]
fn union_29_51() {
    union(29, 51)
}
#[test]
fn delta_29_52() {
    delta(29, 52)
}
#[test]
fn union_29_52() {
    union(29, 52)
}
#[test]
fn delta_29_53() {
    delta(29, 53)
}
#[test]
fn union_29_53() {
    union(29, 53)
}
#[test]
fn delta_29_54() {
    delta(29, 54)
}
#[test]
fn union_29_54() {
    union(29, 54)
}
#[test]
fn delta_29_55() {
    delta(29, 55)
}
#[test]
fn union_29_55() {
    union(29, 55)
}
#[test]
fn delta_29_56() {
    delta(29, 56)
}
#[test]
fn union_29_56() {
    union(29, 56)
}
#[test]
fn delta_29_57() {
    delta(29, 57)
}
#[test]
fn union_29_57() {
    union(29, 57)
}
#[test]
fn delta_29_58() {
    delta(29, 58)
}
#[test]
fn union_29_58() {
    union(29, 58)
}
#[test]
fn delta_29_59() {
    delta(29, 59)
}
#[test]
fn union_29_59() {
    union(29, 59)
}
#[test]
fn delta_29_60() {
    delta(29, 60)
}
#[test]
fn union_29_60() {
    union(29, 60)
}
#[test]
fn delta_29_61() {
    delta(29, 61)
}
#[test]
fn union_29_61() {
    union(29, 61)
}
#[test]
fn delta_29_62() {
    delta(29, 62)
}
#[test]
fn union_29_62() {
    union(29, 62)
}
#[test]
fn delta_29_63() {
    delta(29, 63)
}
#[test]
fn union_29_63() {
    union(29, 63)
}
#[test]
fn delta_30_00() {
    delta(30, 0)
}
#[test]
fn union_30_00() {
    union(30, 0)
}
#[test]
fn delta_30_01() {
    delta(30, 1)
}
#[test]
fn union_30_01() {
    union(30, 1)
}
#[test]
fn delta_30_02() {
    delta(30, 2)
}
#[test]
fn union_30_02() {
    union(30, 2)
}
#[test]
fn delta_30_03() {
    delta(30, 3)
}
#[test]
fn union_30_03() {
    union(30, 3)
}
#[test]
fn delta_30_04() {
    delta(30, 4)
}
#[test]
fn union_30_04() {
    union(30, 4)
}
#[test]
fn delta_30_05() {
    delta(30, 5)
}
#[test]
fn union_30_05() {
    union(30, 5)
}
#[test]
fn delta_30_06() {
    delta(30, 6)
}
#[test]
fn union_30_06() {
    union(30, 6)
}
#[test]
fn delta_30_07() {
    delta(30, 7)
}
#[test]
fn union_30_07() {
    union(30, 7)
}
#[test]
fn delta_30_08() {
    delta(30, 8)
}
#[test]
fn union_30_08() {
    union(30, 8)
}
#[test]
fn delta_30_09() {
    delta(30, 9)
}
#[test]
fn union_30_09() {
    union(30, 9)
}
#[test]
fn delta_30_10() {
    delta(30, 10)
}
#[test]
fn union_30_10() {
    union(30, 10)
}
#[test]
fn delta_30_11() {
    delta(30, 11)
}
#[test]
fn union_30_11() {
    union(30, 11)
}
#[test]
fn delta_30_12() {
    delta(30, 12)
}
#[test]
fn union_30_12() {
    union(30, 12)
}
#[test]
fn delta_30_13() {
    delta(30, 13)
}
#[test]
fn union_30_13() {
    union(30, 13)
}
#[test]
fn delta_30_14() {
    delta(30, 14)
}
#[test]
fn union_30_14() {
    union(30, 14)
}
#[test]
fn delta_30_15() {
    delta(30, 15)
}
#[test]
fn union_30_15() {
    union(30, 15)
}
#[test]
fn delta_30_16() {
    delta(30, 16)
}
#[test]
fn union_30_16() {
    union(30, 16)
}
#[test]
fn delta_30_17() {
    delta(30, 17)
}
#[test]
fn union_30_17() {
    union(30, 17)
}
#[test]
fn delta_30_18() {
    delta(30, 18)
}
#[test]
fn union_30_18() {
    union(30, 18)
}
#[test]
fn delta_30_19() {
    delta(30, 19)
}
#[test]
fn union_30_19() {
    union(30, 19)
}
#[test]
fn delta_30_20() {
    delta(30, 20)
}
#[test]
fn union_30_20() {
    union(30, 20)
}
#[test]
fn delta_30_21() {
    delta(30, 21)
}
#[test]
fn union_30_21() {
    union(30, 21)
}
#[test]
fn delta_30_22() {
    delta(30, 22)
}
#[test]
fn union_30_22() {
    union(30, 22)
}
#[test]
fn delta_30_23() {
    delta(30, 23)
}
#[test]
fn union_30_23() {
    union(30, 23)
}
#[test]
fn delta_30_24() {
    delta(30, 24)
}
#[test]
fn union_30_24() {
    union(30, 24)
}
#[test]
fn delta_30_25() {
    delta(30, 25)
}
#[test]
fn union_30_25() {
    union(30, 25)
}
#[test]
fn delta_30_26() {
    delta(30, 26)
}
#[test]
fn union_30_26() {
    union(30, 26)
}
#[test]
fn delta_30_27() {
    delta(30, 27)
}
#[test]
fn union_30_27() {
    union(30, 27)
}
#[test]
fn delta_30_28() {
    delta(30, 28)
}
#[test]
fn union_30_28() {
    union(30, 28)
}
#[test]
fn delta_30_29() {
    delta(30, 29)
}
#[test]
fn union_30_29() {
    union(30, 29)
}
#[test]
fn delta_30_30() {
    delta(30, 30)
}
#[test]
fn union_30_30() {
    union(30, 30)
}
#[test]
fn delta_30_31() {
    delta(30, 31)
}
#[test]
fn union_30_31() {
    union(30, 31)
}
#[test]
fn delta_30_32() {
    delta(30, 32)
}
#[test]
fn union_30_32() {
    union(30, 32)
}
#[test]
fn delta_30_33() {
    delta(30, 33)
}
#[test]
fn union_30_33() {
    union(30, 33)
}
#[test]
fn delta_30_34() {
    delta(30, 34)
}
#[test]
fn union_30_34() {
    union(30, 34)
}
#[test]
fn delta_30_35() {
    delta(30, 35)
}
#[test]
fn union_30_35() {
    union(30, 35)
}
#[test]
fn delta_30_36() {
    delta(30, 36)
}
#[test]
fn union_30_36() {
    union(30, 36)
}
#[test]
fn delta_30_37() {
    delta(30, 37)
}
#[test]
fn union_30_37() {
    union(30, 37)
}
#[test]
fn delta_30_38() {
    delta(30, 38)
}
#[test]
fn union_30_38() {
    union(30, 38)
}
#[test]
fn delta_30_39() {
    delta(30, 39)
}
#[test]
fn union_30_39() {
    union(30, 39)
}
#[test]
fn delta_30_40() {
    delta(30, 40)
}
#[test]
fn union_30_40() {
    union(30, 40)
}
#[test]
fn delta_30_41() {
    delta(30, 41)
}
#[test]
fn union_30_41() {
    union(30, 41)
}
#[test]
fn delta_30_42() {
    delta(30, 42)
}
#[test]
fn union_30_42() {
    union(30, 42)
}
#[test]
fn delta_30_43() {
    delta(30, 43)
}
#[test]
fn union_30_43() {
    union(30, 43)
}
#[test]
fn delta_30_44() {
    delta(30, 44)
}
#[test]
fn union_30_44() {
    union(30, 44)
}
#[test]
fn delta_30_45() {
    delta(30, 45)
}
#[test]
fn union_30_45() {
    union(30, 45)
}
#[test]
fn delta_30_46() {
    delta(30, 46)
}
#[test]
fn union_30_46() {
    union(30, 46)
}
#[test]
fn delta_30_47() {
    delta(30, 47)
}
#[test]
fn union_30_47() {
    union(30, 47)
}
#[test]
fn delta_30_48() {
    delta(30, 48)
}
#[test]
fn union_30_48() {
    union(30, 48)
}
#[test]
fn delta_30_49() {
    delta(30, 49)
}
#[test]
fn union_30_49() {
    union(30, 49)
}
#[test]
fn delta_30_50() {
    delta(30, 50)
}
#[test]
fn union_30_50() {
    union(30, 50)
}
#[test]
fn delta_30_51() {
    delta(30, 51)
}
#[test]
fn union_30_51() {
    union(30, 51)
}
#[test]
fn delta_30_52() {
    delta(30, 52)
}
#[test]
fn union_30_52() {
    union(30, 52)
}
#[test]
fn delta_30_53() {
    delta(30, 53)
}
#[test]
fn union_30_53() {
    union(30, 53)
}
#[test]
fn delta_30_54() {
    delta(30, 54)
}
#[test]
fn union_30_54() {
    union(30, 54)
}
#[test]
fn delta_30_55() {
    delta(30, 55)
}
#[test]
fn union_30_55() {
    union(30, 55)
}
#[test]
fn delta_30_56() {
    delta(30, 56)
}
#[test]
fn union_30_56() {
    union(30, 56)
}
#[test]
fn delta_30_57() {
    delta(30, 57)
}
#[test]
fn union_30_57() {
    union(30, 57)
}
#[test]
fn delta_30_58() {
    delta(30, 58)
}
#[test]
fn union_30_58() {
    union(30, 58)
}
#[test]
fn delta_30_59() {
    delta(30, 59)
}
#[test]
fn union_30_59() {
    union(30, 59)
}
#[test]
fn delta_30_60() {
    delta(30, 60)
}
#[test]
fn union_30_60() {
    union(30, 60)
}
#[test]
fn delta_30_61() {
    delta(30, 61)
}
#[test]
fn union_30_61() {
    union(30, 61)
}
#[test]
fn delta_30_62() {
    delta(30, 62)
}
#[test]
fn union_30_62() {
    union(30, 62)
}
#[test]
fn delta_30_63() {
    delta(30, 63)
}
#[test]
fn union_30_63() {
    union(30, 63)
}
#[test]
fn delta_31_00() {
    delta(31, 0)
}
#[test]
fn union_31_00() {
    union(31, 0)
}
#[test]
fn delta_31_01() {
    delta(31, 1)
}
#[test]
fn union_31_01() {
    union(31, 1)
}
#[test]
fn delta_31_02() {
    delta(31, 2)
}
#[test]
fn union_31_02() {
    union(31, 2)
}
#[test]
fn delta_31_03() {
    delta(31, 3)
}
#[test]
fn union_31_03() {
    union(31, 3)
}
#[test]
fn delta_31_04() {
    delta(31, 4)
}
#[test]
fn union_31_04() {
    union(31, 4)
}
#[test]
fn delta_31_05() {
    delta(31, 5)
}
#[test]
fn union_31_05() {
    union(31, 5)
}
#[test]
fn delta_31_06() {
    delta(31, 6)
}
#[test]
fn union_31_06() {
    union(31, 6)
}
#[test]
fn delta_31_07() {
    delta(31, 7)
}
#[test]
fn union_31_07() {
    union(31, 7)
}
#[test]
fn delta_31_08() {
    delta(31, 8)
}
#[test]
fn union_31_08() {
    union(31, 8)
}
#[test]
fn delta_31_09() {
    delta(31, 9)
}
#[test]
fn union_31_09() {
    union(31, 9)
}
#[test]
fn delta_31_10() {
    delta(31, 10)
}
#[test]
fn union_31_10() {
    union(31, 10)
}
#[test]
fn delta_31_11() {
    delta(31, 11)
}
#[test]
fn union_31_11() {
    union(31, 11)
}
#[test]
fn delta_31_12() {
    delta(31, 12)
}
#[test]
fn union_31_12() {
    union(31, 12)
}
#[test]
fn delta_31_13() {
    delta(31, 13)
}
#[test]
fn union_31_13() {
    union(31, 13)
}
#[test]
fn delta_31_14() {
    delta(31, 14)
}
#[test]
fn union_31_14() {
    union(31, 14)
}
#[test]
fn delta_31_15() {
    delta(31, 15)
}
#[test]
fn union_31_15() {
    union(31, 15)
}
#[test]
fn delta_31_16() {
    delta(31, 16)
}
#[test]
fn union_31_16() {
    union(31, 16)
}
#[test]
fn delta_31_17() {
    delta(31, 17)
}
#[test]
fn union_31_17() {
    union(31, 17)
}
#[test]
fn delta_31_18() {
    delta(31, 18)
}
#[test]
fn union_31_18() {
    union(31, 18)
}
#[test]
fn delta_31_19() {
    delta(31, 19)
}
#[test]
fn union_31_19() {
    union(31, 19)
}
#[test]
fn delta_31_20() {
    delta(31, 20)
}
#[test]
fn union_31_20() {
    union(31, 20)
}
#[test]
fn delta_31_21() {
    delta(31, 21)
}
#[test]
fn union_31_21() {
    union(31, 21)
}
#[test]
fn delta_31_22() {
    delta(31, 22)
}
#[test]
fn union_31_22() {
    union(31, 22)
}
#[test]
fn delta_31_23() {
    delta(31, 23)
}
#[test]
fn union_31_23() {
    union(31, 23)
}
#[test]
fn delta_31_24() {
    delta(31, 24)
}
#[test]
fn union_31_24() {
    union(31, 24)
}
#[test]
fn delta_31_25() {
    delta(31, 25)
}
#[test]
fn union_31_25() {
    union(31, 25)
}
#[test]
fn delta_31_26() {
    delta(31, 26)
}
#[test]
fn union_31_26() {
    union(31, 26)
}
#[test]
fn delta_31_27() {
    delta(31, 27)
}
#[test]
fn union_31_27() {
    union(31, 27)
}
#[test]
fn delta_31_28() {
    delta(31, 28)
}
#[test]
fn union_31_28() {
    union(31, 28)
}
#[test]
fn delta_31_29() {
    delta(31, 29)
}
#[test]
fn union_31_29() {
    union(31, 29)
}
#[test]
fn delta_31_30() {
    delta(31, 30)
}
#[test]
fn union_31_30() {
    union(31, 30)
}
#[test]
fn delta_31_31() {
    delta(31, 31)
}
#[test]
fn union_31_31() {
    union(31, 31)
}
#[test]
fn delta_31_32() {
    delta(31, 32)
}
#[test]
fn union_31_32() {
    union(31, 32)
}
#[test]
fn delta_31_33() {
    delta(31, 33)
}
#[test]
fn union_31_33() {
    union(31, 33)
}
#[test]
fn delta_31_34() {
    delta(31, 34)
}
#[test]
fn union_31_34() {
    union(31, 34)
}
#[test]
fn delta_31_35() {
    delta(31, 35)
}
#[test]
fn union_31_35() {
    union(31, 35)
}
#[test]
fn delta_31_36() {
    delta(31, 36)
}
#[test]
fn union_31_36() {
    union(31, 36)
}
#[test]
fn delta_31_37() {
    delta(31, 37)
}
#[test]
fn union_31_37() {
    union(31, 37)
}
#[test]
fn delta_31_38() {
    delta(31, 38)
}
#[test]
fn union_31_38() {
    union(31, 38)
}
#[test]
fn delta_31_39() {
    delta(31, 39)
}
#[test]
fn union_31_39() {
    union(31, 39)
}
#[test]
fn delta_31_40() {
    delta(31, 40)
}
#[test]
fn union_31_40() {
    union(31, 40)
}
#[test]
fn delta_31_41() {
    delta(31, 41)
}
#[test]
fn union_31_41() {
    union(31, 41)
}
#[test]
fn delta_31_42() {
    delta(31, 42)
}
#[test]
fn union_31_42() {
    union(31, 42)
}
#[test]
fn delta_31_43() {
    delta(31, 43)
}
#[test]
fn union_31_43() {
    union(31, 43)
}
#[test]
fn delta_31_44() {
    delta(31, 44)
}
#[test]
fn union_31_44() {
    union(31, 44)
}
#[test]
fn delta_31_45() {
    delta(31, 45)
}
#[test]
fn union_31_45() {
    union(31, 45)
}
#[test]
fn delta_31_46() {
    delta(31, 46)
}
#[test]
fn union_31_46() {
    union(31, 46)
}
#[test]
fn delta_31_47() {
    delta(31, 47)
}
#[test]
fn union_31_47() {
    union(31, 47)
}
#[test]
fn delta_31_48() {
    delta(31, 48)
}
#[test]
fn union_31_48() {
    union(31, 48)
}
#[test]
fn delta_31_49() {
    delta(31, 49)
}
#[test]
fn union_31_49() {
    union(31, 49)
}
#[test]
fn delta_31_50() {
    delta(31, 50)
}
#[test]
fn union_31_50() {
    union(31, 50)
}
#[test]
fn delta_31_51() {
    delta(31, 51)
}
#[test]
fn union_31_51() {
    union(31, 51)
}
#[test]
fn delta_31_52() {
    delta(31, 52)
}
#[test]
fn union_31_52() {
    union(31, 52)
}
#[test]
fn delta_31_53() {
    delta(31, 53)
}
#[test]
fn union_31_53() {
    union(31, 53)
}
#[test]
fn delta_31_54() {
    delta(31, 54)
}
#[test]
fn union_31_54() {
    union(31, 54)
}
#[test]
fn delta_31_55() {
    delta(31, 55)
}
#[test]
fn union_31_55() {
    union(31, 55)
}
#[test]
fn delta_31_56() {
    delta(31, 56)
}
#[test]
fn union_31_56() {
    union(31, 56)
}
#[test]
fn delta_31_57() {
    delta(31, 57)
}
#[test]
fn union_31_57() {
    union(31, 57)
}
#[test]
fn delta_31_58() {
    delta(31, 58)
}
#[test]
fn union_31_58() {
    union(31, 58)
}
#[test]
fn delta_31_59() {
    delta(31, 59)
}
#[test]
fn union_31_59() {
    union(31, 59)
}
#[test]
fn delta_31_60() {
    delta(31, 60)
}
#[test]
fn union_31_60() {
    union(31, 60)
}
#[test]
fn delta_31_61() {
    delta(31, 61)
}
#[test]
fn union_31_61() {
    union(31, 61)
}
#[test]
fn delta_31_62() {
    delta(31, 62)
}
#[test]
fn union_31_62() {
    union(31, 62)
}
#[test]
fn delta_31_63() {
    delta(31, 63)
}
#[test]
fn union_31_63() {
    union(31, 63)
}
#[test]
fn delta_32_00() {
    delta(32, 0)
}
#[test]
fn union_32_00() {
    union(32, 0)
}
#[test]
fn delta_32_01() {
    delta(32, 1)
}
#[test]
fn union_32_01() {
    union(32, 1)
}
#[test]
fn delta_32_02() {
    delta(32, 2)
}
#[test]
fn union_32_02() {
    union(32, 2)
}
#[test]
fn delta_32_03() {
    delta(32, 3)
}
#[test]
fn union_32_03() {
    union(32, 3)
}
#[test]
fn delta_32_04() {
    delta(32, 4)
}
#[test]
fn union_32_04() {
    union(32, 4)
}
#[test]
fn delta_32_05() {
    delta(32, 5)
}
#[test]
fn union_32_05() {
    union(32, 5)
}
#[test]
fn delta_32_06() {
    delta(32, 6)
}
#[test]
fn union_32_06() {
    union(32, 6)
}
#[test]
fn delta_32_07() {
    delta(32, 7)
}
#[test]
fn union_32_07() {
    union(32, 7)
}
#[test]
fn delta_32_08() {
    delta(32, 8)
}
#[test]
fn union_32_08() {
    union(32, 8)
}
#[test]
fn delta_32_09() {
    delta(32, 9)
}
#[test]
fn union_32_09() {
    union(32, 9)
}
#[test]
fn delta_32_10() {
    delta(32, 10)
}
#[test]
fn union_32_10() {
    union(32, 10)
}
#[test]
fn delta_32_11() {
    delta(32, 11)
}
#[test]
fn union_32_11() {
    union(32, 11)
}
#[test]
fn delta_32_12() {
    delta(32, 12)
}
#[test]
fn union_32_12() {
    union(32, 12)
}
#[test]
fn delta_32_13() {
    delta(32, 13)
}
#[test]
fn union_32_13() {
    union(32, 13)
}
#[test]
fn delta_32_14() {
    delta(32, 14)
}
#[test]
fn union_32_14() {
    union(32, 14)
}
#[test]
fn delta_32_15() {
    delta(32, 15)
}
#[test]
fn union_32_15() {
    union(32, 15)
}
#[test]
fn delta_32_16() {
    delta(32, 16)
}
#[test]
fn union_32_16() {
    union(32, 16)
}
#[test]
fn delta_32_17() {
    delta(32, 17)
}
#[test]
fn union_32_17() {
    union(32, 17)
}
#[test]
fn delta_32_18() {
    delta(32, 18)
}
#[test]
fn union_32_18() {
    union(32, 18)
}
#[test]
fn delta_32_19() {
    delta(32, 19)
}
#[test]
fn union_32_19() {
    union(32, 19)
}
#[test]
fn delta_32_20() {
    delta(32, 20)
}
#[test]
fn union_32_20() {
    union(32, 20)
}
#[test]
fn delta_32_21() {
    delta(32, 21)
}
#[test]
fn union_32_21() {
    union(32, 21)
}
#[test]
fn delta_32_22() {
    delta(32, 22)
}
#[test]
fn union_32_22() {
    union(32, 22)
}
#[test]
fn delta_32_23() {
    delta(32, 23)
}
#[test]
fn union_32_23() {
    union(32, 23)
}
#[test]
fn delta_32_24() {
    delta(32, 24)
}
#[test]
fn union_32_24() {
    union(32, 24)
}
#[test]
fn delta_32_25() {
    delta(32, 25)
}
#[test]
fn union_32_25() {
    union(32, 25)
}
#[test]
fn delta_32_26() {
    delta(32, 26)
}
#[test]
fn union_32_26() {
    union(32, 26)
}
#[test]
fn delta_32_27() {
    delta(32, 27)
}
#[test]
fn union_32_27() {
    union(32, 27)
}
#[test]
fn delta_32_28() {
    delta(32, 28)
}
#[test]
fn union_32_28() {
    union(32, 28)
}
#[test]
fn delta_32_29() {
    delta(32, 29)
}
#[test]
fn union_32_29() {
    union(32, 29)
}
#[test]
fn delta_32_30() {
    delta(32, 30)
}
#[test]
fn union_32_30() {
    union(32, 30)
}
#[test]
fn delta_32_31() {
    delta(32, 31)
}
#[test]
fn union_32_31() {
    union(32, 31)
}
#[test]
fn delta_32_32() {
    delta(32, 32)
}
#[test]
fn union_32_32() {
    union(32, 32)
}
#[test]
fn delta_32_33() {
    delta(32, 33)
}
#[test]
fn union_32_33() {
    union(32, 33)
}
#[test]
fn delta_32_34() {
    delta(32, 34)
}
#[test]
fn union_32_34() {
    union(32, 34)
}
#[test]
fn delta_32_35() {
    delta(32, 35)
}
#[test]
fn union_32_35() {
    union(32, 35)
}
#[test]
fn delta_32_36() {
    delta(32, 36)
}
#[test]
fn union_32_36() {
    union(32, 36)
}
#[test]
fn delta_32_37() {
    delta(32, 37)
}
#[test]
fn union_32_37() {
    union(32, 37)
}
#[test]
fn delta_32_38() {
    delta(32, 38)
}
#[test]
fn union_32_38() {
    union(32, 38)
}
#[test]
fn delta_32_39() {
    delta(32, 39)
}
#[test]
fn union_32_39() {
    union(32, 39)
}
#[test]
fn delta_32_40() {
    delta(32, 40)
}
#[test]
fn union_32_40() {
    union(32, 40)
}
#[test]
fn delta_32_41() {
    delta(32, 41)
}
#[test]
fn union_32_41() {
    union(32, 41)
}
#[test]
fn delta_32_42() {
    delta(32, 42)
}
#[test]
fn union_32_42() {
    union(32, 42)
}
#[test]
fn delta_32_43() {
    delta(32, 43)
}
#[test]
fn union_32_43() {
    union(32, 43)
}
#[test]
fn delta_32_44() {
    delta(32, 44)
}
#[test]
fn union_32_44() {
    union(32, 44)
}
#[test]
fn delta_32_45() {
    delta(32, 45)
}
#[test]
fn union_32_45() {
    union(32, 45)
}
#[test]
fn delta_32_46() {
    delta(32, 46)
}
#[test]
fn union_32_46() {
    union(32, 46)
}
#[test]
fn delta_32_47() {
    delta(32, 47)
}
#[test]
fn union_32_47() {
    union(32, 47)
}
#[test]
fn delta_32_48() {
    delta(32, 48)
}
#[test]
fn union_32_48() {
    union(32, 48)
}
#[test]
fn delta_32_49() {
    delta(32, 49)
}
#[test]
fn union_32_49() {
    union(32, 49)
}
#[test]
fn delta_32_50() {
    delta(32, 50)
}
#[test]
fn union_32_50() {
    union(32, 50)
}
#[test]
fn delta_32_51() {
    delta(32, 51)
}
#[test]
fn union_32_51() {
    union(32, 51)
}
#[test]
fn delta_32_52() {
    delta(32, 52)
}
#[test]
fn union_32_52() {
    union(32, 52)
}
#[test]
fn delta_32_53() {
    delta(32, 53)
}
#[test]
fn union_32_53() {
    union(32, 53)
}
#[test]
fn delta_32_54() {
    delta(32, 54)
}
#[test]
fn union_32_54() {
    union(32, 54)
}
#[test]
fn delta_32_55() {
    delta(32, 55)
}
#[test]
fn union_32_55() {
    union(32, 55)
}
#[test]
fn delta_32_56() {
    delta(32, 56)
}
#[test]
fn union_32_56() {
    union(32, 56)
}
#[test]
fn delta_32_57() {
    delta(32, 57)
}
#[test]
fn union_32_57() {
    union(32, 57)
}
#[test]
fn delta_32_58() {
    delta(32, 58)
}
#[test]
fn union_32_58() {
    union(32, 58)
}
#[test]
fn delta_32_59() {
    delta(32, 59)
}
#[test]
fn union_32_59() {
    union(32, 59)
}
#[test]
fn delta_32_60() {
    delta(32, 60)
}
#[test]
fn union_32_60() {
    union(32, 60)
}
#[test]
fn delta_32_61() {
    delta(32, 61)
}
#[test]
fn union_32_61() {
    union(32, 61)
}
#[test]
fn delta_32_62() {
    delta(32, 62)
}
#[test]
fn union_32_62() {
    union(32, 62)
}
#[test]
fn delta_32_63() {
    delta(32, 63)
}
#[test]
fn union_32_63() {
    union(32, 63)
}
#[test]
fn delta_33_00() {
    delta(33, 0)
}
#[test]
fn union_33_00() {
    union(33, 0)
}
#[test]
fn delta_33_01() {
    delta(33, 1)
}
#[test]
fn union_33_01() {
    union(33, 1)
}
#[test]
fn delta_33_02() {
    delta(33, 2)
}
#[test]
fn union_33_02() {
    union(33, 2)
}
#[test]
fn delta_33_03() {
    delta(33, 3)
}
#[test]
fn union_33_03() {
    union(33, 3)
}
#[test]
fn delta_33_04() {
    delta(33, 4)
}
#[test]
fn union_33_04() {
    union(33, 4)
}
#[test]
fn delta_33_05() {
    delta(33, 5)
}
#[test]
fn union_33_05() {
    union(33, 5)
}
#[test]
fn delta_33_06() {
    delta(33, 6)
}
#[test]
fn union_33_06() {
    union(33, 6)
}
#[test]
fn delta_33_07() {
    delta(33, 7)
}
#[test]
fn union_33_07() {
    union(33, 7)
}
#[test]
fn delta_33_08() {
    delta(33, 8)
}
#[test]
fn union_33_08() {
    union(33, 8)
}
#[test]
fn delta_33_09() {
    delta(33, 9)
}
#[test]
fn union_33_09() {
    union(33, 9)
}
#[test]
fn delta_33_10() {
    delta(33, 10)
}
#[test]
fn union_33_10() {
    union(33, 10)
}
#[test]
fn delta_33_11() {
    delta(33, 11)
}
#[test]
fn union_33_11() {
    union(33, 11)
}
#[test]
fn delta_33_12() {
    delta(33, 12)
}
#[test]
fn union_33_12() {
    union(33, 12)
}
#[test]
fn delta_33_13() {
    delta(33, 13)
}
#[test]
fn union_33_13() {
    union(33, 13)
}
#[test]
fn delta_33_14() {
    delta(33, 14)
}
#[test]
fn union_33_14() {
    union(33, 14)
}
#[test]
fn delta_33_15() {
    delta(33, 15)
}
#[test]
fn union_33_15() {
    union(33, 15)
}
#[test]
fn delta_33_16() {
    delta(33, 16)
}
#[test]
fn union_33_16() {
    union(33, 16)
}
#[test]
fn delta_33_17() {
    delta(33, 17)
}
#[test]
fn union_33_17() {
    union(33, 17)
}
#[test]
fn delta_33_18() {
    delta(33, 18)
}
#[test]
fn union_33_18() {
    union(33, 18)
}
#[test]
fn delta_33_19() {
    delta(33, 19)
}
#[test]
fn union_33_19() {
    union(33, 19)
}
#[test]
fn delta_33_20() {
    delta(33, 20)
}
#[test]
fn union_33_20() {
    union(33, 20)
}
#[test]
fn delta_33_21() {
    delta(33, 21)
}
#[test]
fn union_33_21() {
    union(33, 21)
}
#[test]
fn delta_33_22() {
    delta(33, 22)
}
#[test]
fn union_33_22() {
    union(33, 22)
}
#[test]
fn delta_33_23() {
    delta(33, 23)
}
#[test]
fn union_33_23() {
    union(33, 23)
}
#[test]
fn delta_33_24() {
    delta(33, 24)
}
#[test]
fn union_33_24() {
    union(33, 24)
}
#[test]
fn delta_33_25() {
    delta(33, 25)
}
#[test]
fn union_33_25() {
    union(33, 25)
}
#[test]
fn delta_33_26() {
    delta(33, 26)
}
#[test]
fn union_33_26() {
    union(33, 26)
}
#[test]
fn delta_33_27() {
    delta(33, 27)
}
#[test]
fn union_33_27() {
    union(33, 27)
}
#[test]
fn delta_33_28() {
    delta(33, 28)
}
#[test]
fn union_33_28() {
    union(33, 28)
}
#[test]
fn delta_33_29() {
    delta(33, 29)
}
#[test]
fn union_33_29() {
    union(33, 29)
}
#[test]
fn delta_33_30() {
    delta(33, 30)
}
#[test]
fn union_33_30() {
    union(33, 30)
}
#[test]
fn delta_33_31() {
    delta(33, 31)
}
#[test]
fn union_33_31() {
    union(33, 31)
}
#[test]
fn delta_33_32() {
    delta(33, 32)
}
#[test]
fn union_33_32() {
    union(33, 32)
}
#[test]
fn delta_33_33() {
    delta(33, 33)
}
#[test]
fn union_33_33() {
    union(33, 33)
}
#[test]
fn delta_33_34() {
    delta(33, 34)
}
#[test]
fn union_33_34() {
    union(33, 34)
}
#[test]
fn delta_33_35() {
    delta(33, 35)
}
#[test]
fn union_33_35() {
    union(33, 35)
}
#[test]
fn delta_33_36() {
    delta(33, 36)
}
#[test]
fn union_33_36() {
    union(33, 36)
}
#[test]
fn delta_33_37() {
    delta(33, 37)
}
#[test]
fn union_33_37() {
    union(33, 37)
}
#[test]
fn delta_33_38() {
    delta(33, 38)
}
#[test]
fn union_33_38() {
    union(33, 38)
}
#[test]
fn delta_33_39() {
    delta(33, 39)
}
#[test]
fn union_33_39() {
    union(33, 39)
}
#[test]
fn delta_33_40() {
    delta(33, 40)
}
#[test]
fn union_33_40() {
    union(33, 40)
}
#[test]
fn delta_33_41() {
    delta(33, 41)
}
#[test]
fn union_33_41() {
    union(33, 41)
}
#[test]
fn delta_33_42() {
    delta(33, 42)
}
#[test]
fn union_33_42() {
    union(33, 42)
}
#[test]
fn delta_33_43() {
    delta(33, 43)
}
#[test]
fn union_33_43() {
    union(33, 43)
}
#[test]
fn delta_33_44() {
    delta(33, 44)
}
#[test]
fn union_33_44() {
    union(33, 44)
}
#[test]
fn delta_33_45() {
    delta(33, 45)
}
#[test]
fn union_33_45() {
    union(33, 45)
}
#[test]
fn delta_33_46() {
    delta(33, 46)
}
#[test]
fn union_33_46() {
    union(33, 46)
}
#[test]
fn delta_33_47() {
    delta(33, 47)
}
#[test]
fn union_33_47() {
    union(33, 47)
}
#[test]
fn delta_33_48() {
    delta(33, 48)
}
#[test]
fn union_33_48() {
    union(33, 48)
}
#[test]
fn delta_33_49() {
    delta(33, 49)
}
#[test]
fn union_33_49() {
    union(33, 49)
}
#[test]
fn delta_33_50() {
    delta(33, 50)
}
#[test]
fn union_33_50() {
    union(33, 50)
}
#[test]
fn delta_33_51() {
    delta(33, 51)
}
#[test]
fn union_33_51() {
    union(33, 51)
}
#[test]
fn delta_33_52() {
    delta(33, 52)
}
#[test]
fn union_33_52() {
    union(33, 52)
}
#[test]
fn delta_33_53() {
    delta(33, 53)
}
#[test]
fn union_33_53() {
    union(33, 53)
}
#[test]
fn delta_33_54() {
    delta(33, 54)
}
#[test]
fn union_33_54() {
    union(33, 54)
}
#[test]
fn delta_33_55() {
    delta(33, 55)
}
#[test]
fn union_33_55() {
    union(33, 55)
}
#[test]
fn delta_33_56() {
    delta(33, 56)
}
#[test]
fn union_33_56() {
    union(33, 56)
}
#[test]
fn delta_33_57() {
    delta(33, 57)
}
#[test]
fn union_33_57() {
    union(33, 57)
}
#[test]
fn delta_33_58() {
    delta(33, 58)
}
#[test]
fn union_33_58() {
    union(33, 58)
}
#[test]
fn delta_33_59() {
    delta(33, 59)
}
#[test]
fn union_33_59() {
    union(33, 59)
}
#[test]
fn delta_33_60() {
    delta(33, 60)
}
#[test]
fn union_33_60() {
    union(33, 60)
}
#[test]
fn delta_33_61() {
    delta(33, 61)
}
#[test]
fn union_33_61() {
    union(33, 61)
}
#[test]
fn delta_33_62() {
    delta(33, 62)
}
#[test]
fn union_33_62() {
    union(33, 62)
}
#[test]
fn delta_33_63() {
    delta(33, 63)
}
#[test]
fn union_33_63() {
    union(33, 63)
}
#[test]
fn delta_34_00() {
    delta(34, 0)
}
#[test]
fn union_34_00() {
    union(34, 0)
}
#[test]
fn delta_34_01() {
    delta(34, 1)
}
#[test]
fn union_34_01() {
    union(34, 1)
}
#[test]
fn delta_34_02() {
    delta(34, 2)
}
#[test]
fn union_34_02() {
    union(34, 2)
}
#[test]
fn delta_34_03() {
    delta(34, 3)
}
#[test]
fn union_34_03() {
    union(34, 3)
}
#[test]
fn delta_34_04() {
    delta(34, 4)
}
#[test]
fn union_34_04() {
    union(34, 4)
}
#[test]
fn delta_34_05() {
    delta(34, 5)
}
#[test]
fn union_34_05() {
    union(34, 5)
}
#[test]
fn delta_34_06() {
    delta(34, 6)
}
#[test]
fn union_34_06() {
    union(34, 6)
}
#[test]
fn delta_34_07() {
    delta(34, 7)
}
#[test]
fn union_34_07() {
    union(34, 7)
}
#[test]
fn delta_34_08() {
    delta(34, 8)
}
#[test]
fn union_34_08() {
    union(34, 8)
}
#[test]
fn delta_34_09() {
    delta(34, 9)
}
#[test]
fn union_34_09() {
    union(34, 9)
}
#[test]
fn delta_34_10() {
    delta(34, 10)
}
#[test]
fn union_34_10() {
    union(34, 10)
}
#[test]
fn delta_34_11() {
    delta(34, 11)
}
#[test]
fn union_34_11() {
    union(34, 11)
}
#[test]
fn delta_34_12() {
    delta(34, 12)
}
#[test]
fn union_34_12() {
    union(34, 12)
}
#[test]
fn delta_34_13() {
    delta(34, 13)
}
#[test]
fn union_34_13() {
    union(34, 13)
}
#[test]
fn delta_34_14() {
    delta(34, 14)
}
#[test]
fn union_34_14() {
    union(34, 14)
}
#[test]
fn delta_34_15() {
    delta(34, 15)
}
#[test]
fn union_34_15() {
    union(34, 15)
}
#[test]
fn delta_34_16() {
    delta(34, 16)
}
#[test]
fn union_34_16() {
    union(34, 16)
}
#[test]
fn delta_34_17() {
    delta(34, 17)
}
#[test]
fn union_34_17() {
    union(34, 17)
}
#[test]
fn delta_34_18() {
    delta(34, 18)
}
#[test]
fn union_34_18() {
    union(34, 18)
}
#[test]
fn delta_34_19() {
    delta(34, 19)
}
#[test]
fn union_34_19() {
    union(34, 19)
}
#[test]
fn delta_34_20() {
    delta(34, 20)
}
#[test]
fn union_34_20() {
    union(34, 20)
}
#[test]
fn delta_34_21() {
    delta(34, 21)
}
#[test]
fn union_34_21() {
    union(34, 21)
}
#[test]
fn delta_34_22() {
    delta(34, 22)
}
#[test]
fn union_34_22() {
    union(34, 22)
}
#[test]
fn delta_34_23() {
    delta(34, 23)
}
#[test]
fn union_34_23() {
    union(34, 23)
}
#[test]
fn delta_34_24() {
    delta(34, 24)
}
#[test]
fn union_34_24() {
    union(34, 24)
}
#[test]
fn delta_34_25() {
    delta(34, 25)
}
#[test]
fn union_34_25() {
    union(34, 25)
}
#[test]
fn delta_34_26() {
    delta(34, 26)
}
#[test]
fn union_34_26() {
    union(34, 26)
}
#[test]
fn delta_34_27() {
    delta(34, 27)
}
#[test]
fn union_34_27() {
    union(34, 27)
}
#[test]
fn delta_34_28() {
    delta(34, 28)
}
#[test]
fn union_34_28() {
    union(34, 28)
}
#[test]
fn delta_34_29() {
    delta(34, 29)
}
#[test]
fn union_34_29() {
    union(34, 29)
}
#[test]
fn delta_34_30() {
    delta(34, 30)
}
#[test]
fn union_34_30() {
    union(34, 30)
}
#[test]
fn delta_34_31() {
    delta(34, 31)
}
#[test]
fn union_34_31() {
    union(34, 31)
}
#[test]
fn delta_34_32() {
    delta(34, 32)
}
#[test]
fn union_34_32() {
    union(34, 32)
}
#[test]
fn delta_34_33() {
    delta(34, 33)
}
#[test]
fn union_34_33() {
    union(34, 33)
}
#[test]
fn delta_34_34() {
    delta(34, 34)
}
#[test]
fn union_34_34() {
    union(34, 34)
}
#[test]
fn delta_34_35() {
    delta(34, 35)
}
#[test]
fn union_34_35() {
    union(34, 35)
}
#[test]
fn delta_34_36() {
    delta(34, 36)
}
#[test]
fn union_34_36() {
    union(34, 36)
}
#[test]
fn delta_34_37() {
    delta(34, 37)
}
#[test]
fn union_34_37() {
    union(34, 37)
}
#[test]
fn delta_34_38() {
    delta(34, 38)
}
#[test]
fn union_34_38() {
    union(34, 38)
}
#[test]
fn delta_34_39() {
    delta(34, 39)
}
#[test]
fn union_34_39() {
    union(34, 39)
}
#[test]
fn delta_34_40() {
    delta(34, 40)
}
#[test]
fn union_34_40() {
    union(34, 40)
}
#[test]
fn delta_34_41() {
    delta(34, 41)
}
#[test]
fn union_34_41() {
    union(34, 41)
}
#[test]
fn delta_34_42() {
    delta(34, 42)
}
#[test]
fn union_34_42() {
    union(34, 42)
}
#[test]
fn delta_34_43() {
    delta(34, 43)
}
#[test]
fn union_34_43() {
    union(34, 43)
}
#[test]
fn delta_34_44() {
    delta(34, 44)
}
#[test]
fn union_34_44() {
    union(34, 44)
}
#[test]
fn delta_34_45() {
    delta(34, 45)
}
#[test]
fn union_34_45() {
    union(34, 45)
}
#[test]
fn delta_34_46() {
    delta(34, 46)
}
#[test]
fn union_34_46() {
    union(34, 46)
}
#[test]
fn delta_34_47() {
    delta(34, 47)
}
#[test]
fn union_34_47() {
    union(34, 47)
}
#[test]
fn delta_34_48() {
    delta(34, 48)
}
#[test]
fn union_34_48() {
    union(34, 48)
}
#[test]
fn delta_34_49() {
    delta(34, 49)
}
#[test]
fn union_34_49() {
    union(34, 49)
}
#[test]
fn delta_34_50() {
    delta(34, 50)
}
#[test]
fn union_34_50() {
    union(34, 50)
}
#[test]
fn delta_34_51() {
    delta(34, 51)
}
#[test]
fn union_34_51() {
    union(34, 51)
}
#[test]
fn delta_34_52() {
    delta(34, 52)
}
#[test]
fn union_34_52() {
    union(34, 52)
}
#[test]
fn delta_34_53() {
    delta(34, 53)
}
#[test]
fn union_34_53() {
    union(34, 53)
}
#[test]
fn delta_34_54() {
    delta(34, 54)
}
#[test]
fn union_34_54() {
    union(34, 54)
}
#[test]
fn delta_34_55() {
    delta(34, 55)
}
#[test]
fn union_34_55() {
    union(34, 55)
}
#[test]
fn delta_34_56() {
    delta(34, 56)
}
#[test]
fn union_34_56() {
    union(34, 56)
}
#[test]
fn delta_34_57() {
    delta(34, 57)
}
#[test]
fn union_34_57() {
    union(34, 57)
}
#[test]
fn delta_34_58() {
    delta(34, 58)
}
#[test]
fn union_34_58() {
    union(34, 58)
}
#[test]
fn delta_34_59() {
    delta(34, 59)
}
#[test]
fn union_34_59() {
    union(34, 59)
}
#[test]
fn delta_34_60() {
    delta(34, 60)
}
#[test]
fn union_34_60() {
    union(34, 60)
}
#[test]
fn delta_34_61() {
    delta(34, 61)
}
#[test]
fn union_34_61() {
    union(34, 61)
}
#[test]
fn delta_34_62() {
    delta(34, 62)
}
#[test]
fn union_34_62() {
    union(34, 62)
}
#[test]
fn delta_34_63() {
    delta(34, 63)
}
#[test]
fn union_34_63() {
    union(34, 63)
}
#[test]
fn delta_35_00() {
    delta(35, 0)
}
#[test]
fn union_35_00() {
    union(35, 0)
}
#[test]
fn delta_35_01() {
    delta(35, 1)
}
#[test]
fn union_35_01() {
    union(35, 1)
}
#[test]
fn delta_35_02() {
    delta(35, 2)
}
#[test]
fn union_35_02() {
    union(35, 2)
}
#[test]
fn delta_35_03() {
    delta(35, 3)
}
#[test]
fn union_35_03() {
    union(35, 3)
}
#[test]
fn delta_35_04() {
    delta(35, 4)
}
#[test]
fn union_35_04() {
    union(35, 4)
}
#[test]
fn delta_35_05() {
    delta(35, 5)
}
#[test]
fn union_35_05() {
    union(35, 5)
}
#[test]
fn delta_35_06() {
    delta(35, 6)
}
#[test]
fn union_35_06() {
    union(35, 6)
}
#[test]
fn delta_35_07() {
    delta(35, 7)
}
#[test]
fn union_35_07() {
    union(35, 7)
}
#[test]
fn delta_35_08() {
    delta(35, 8)
}
#[test]
fn union_35_08() {
    union(35, 8)
}
#[test]
fn delta_35_09() {
    delta(35, 9)
}
#[test]
fn union_35_09() {
    union(35, 9)
}
#[test]
fn delta_35_10() {
    delta(35, 10)
}
#[test]
fn union_35_10() {
    union(35, 10)
}
#[test]
fn delta_35_11() {
    delta(35, 11)
}
#[test]
fn union_35_11() {
    union(35, 11)
}
#[test]
fn delta_35_12() {
    delta(35, 12)
}
#[test]
fn union_35_12() {
    union(35, 12)
}
#[test]
fn delta_35_13() {
    delta(35, 13)
}
#[test]
fn union_35_13() {
    union(35, 13)
}
#[test]
fn delta_35_14() {
    delta(35, 14)
}
#[test]
fn union_35_14() {
    union(35, 14)
}
#[test]
fn delta_35_15() {
    delta(35, 15)
}
#[test]
fn union_35_15() {
    union(35, 15)
}
#[test]
fn delta_35_16() {
    delta(35, 16)
}
#[test]
fn union_35_16() {
    union(35, 16)
}
#[test]
fn delta_35_17() {
    delta(35, 17)
}
#[test]
fn union_35_17() {
    union(35, 17)
}
#[test]
fn delta_35_18() {
    delta(35, 18)
}
#[test]
fn union_35_18() {
    union(35, 18)
}
#[test]
fn delta_35_19() {
    delta(35, 19)
}
#[test]
fn union_35_19() {
    union(35, 19)
}
#[test]
fn delta_35_20() {
    delta(35, 20)
}
#[test]
fn union_35_20() {
    union(35, 20)
}
#[test]
fn delta_35_21() {
    delta(35, 21)
}
#[test]
fn union_35_21() {
    union(35, 21)
}
#[test]
fn delta_35_22() {
    delta(35, 22)
}
#[test]
fn union_35_22() {
    union(35, 22)
}
#[test]
fn delta_35_23() {
    delta(35, 23)
}
#[test]
fn union_35_23() {
    union(35, 23)
}
#[test]
fn delta_35_24() {
    delta(35, 24)
}
#[test]
fn union_35_24() {
    union(35, 24)
}
#[test]
fn delta_35_25() {
    delta(35, 25)
}
#[test]
fn union_35_25() {
    union(35, 25)
}
#[test]
fn delta_35_26() {
    delta(35, 26)
}
#[test]
fn union_35_26() {
    union(35, 26)
}
#[test]
fn delta_35_27() {
    delta(35, 27)
}
#[test]
fn union_35_27() {
    union(35, 27)
}
#[test]
fn delta_35_28() {
    delta(35, 28)
}
#[test]
fn union_35_28() {
    union(35, 28)
}
#[test]
fn delta_35_29() {
    delta(35, 29)
}
#[test]
fn union_35_29() {
    union(35, 29)
}
#[test]
fn delta_35_30() {
    delta(35, 30)
}
#[test]
fn union_35_30() {
    union(35, 30)
}
#[test]
fn delta_35_31() {
    delta(35, 31)
}
#[test]
fn union_35_31() {
    union(35, 31)
}
#[test]
fn delta_35_32() {
    delta(35, 32)
}
#[test]
fn union_35_32() {
    union(35, 32)
}
#[test]
fn delta_35_33() {
    delta(35, 33)
}
#[test]
fn union_35_33() {
    union(35, 33)
}
#[test]
fn delta_35_34() {
    delta(35, 34)
}
#[test]
fn union_35_34() {
    union(35, 34)
}
#[test]
fn delta_35_35() {
    delta(35, 35)
}
#[test]
fn union_35_35() {
    union(35, 35)
}
#[test]
fn delta_35_36() {
    delta(35, 36)
}
#[test]
fn union_35_36() {
    union(35, 36)
}
#[test]
fn delta_35_37() {
    delta(35, 37)
}
#[test]
fn union_35_37() {
    union(35, 37)
}
#[test]
fn delta_35_38() {
    delta(35, 38)
}
#[test]
fn union_35_38() {
    union(35, 38)
}
#[test]
fn delta_35_39() {
    delta(35, 39)
}
#[test]
fn union_35_39() {
    union(35, 39)
}
#[test]
fn delta_35_40() {
    delta(35, 40)
}
#[test]
fn union_35_40() {
    union(35, 40)
}
#[test]
fn delta_35_41() {
    delta(35, 41)
}
#[test]
fn union_35_41() {
    union(35, 41)
}
#[test]
fn delta_35_42() {
    delta(35, 42)
}
#[test]
fn union_35_42() {
    union(35, 42)
}
#[test]
fn delta_35_43() {
    delta(35, 43)
}
#[test]
fn union_35_43() {
    union(35, 43)
}
#[test]
fn delta_35_44() {
    delta(35, 44)
}
#[test]
fn union_35_44() {
    union(35, 44)
}
#[test]
fn delta_35_45() {
    delta(35, 45)
}
#[test]
fn union_35_45() {
    union(35, 45)
}
#[test]
fn delta_35_46() {
    delta(35, 46)
}
#[test]
fn union_35_46() {
    union(35, 46)
}
#[test]
fn delta_35_47() {
    delta(35, 47)
}
#[test]
fn union_35_47() {
    union(35, 47)
}
#[test]
fn delta_35_48() {
    delta(35, 48)
}
#[test]
fn union_35_48() {
    union(35, 48)
}
#[test]
fn delta_35_49() {
    delta(35, 49)
}
#[test]
fn union_35_49() {
    union(35, 49)
}
#[test]
fn delta_35_50() {
    delta(35, 50)
}
#[test]
fn union_35_50() {
    union(35, 50)
}
#[test]
fn delta_35_51() {
    delta(35, 51)
}
#[test]
fn union_35_51() {
    union(35, 51)
}
#[test]
fn delta_35_52() {
    delta(35, 52)
}
#[test]
fn union_35_52() {
    union(35, 52)
}
#[test]
fn delta_35_53() {
    delta(35, 53)
}
#[test]
fn union_35_53() {
    union(35, 53)
}
#[test]
fn delta_35_54() {
    delta(35, 54)
}
#[test]
fn union_35_54() {
    union(35, 54)
}
#[test]
fn delta_35_55() {
    delta(35, 55)
}
#[test]
fn union_35_55() {
    union(35, 55)
}
#[test]
fn delta_35_56() {
    delta(35, 56)
}
#[test]
fn union_35_56() {
    union(35, 56)
}
#[test]
fn delta_35_57() {
    delta(35, 57)
}
#[test]
fn union_35_57() {
    union(35, 57)
}
#[test]
fn delta_35_58() {
    delta(35, 58)
}
#[test]
fn union_35_58() {
    union(35, 58)
}
#[test]
fn delta_35_59() {
    delta(35, 59)
}
#[test]
fn union_35_59() {
    union(35, 59)
}
#[test]
fn delta_35_60() {
    delta(35, 60)
}
#[test]
fn union_35_60() {
    union(35, 60)
}
#[test]
fn delta_35_61() {
    delta(35, 61)
}
#[test]
fn union_35_61() {
    union(35, 61)
}
#[test]
fn delta_35_62() {
    delta(35, 62)
}
#[test]
fn union_35_62() {
    union(35, 62)
}
#[test]
fn delta_35_63() {
    delta(35, 63)
}
#[test]
fn union_35_63() {
    union(35, 63)
}
#[test]
fn delta_36_00() {
    delta(36, 0)
}
#[test]
fn union_36_00() {
    union(36, 0)
}
#[test]
fn delta_36_01() {
    delta(36, 1)
}
#[test]
fn union_36_01() {
    union(36, 1)
}
#[test]
fn delta_36_02() {
    delta(36, 2)
}
#[test]
fn union_36_02() {
    union(36, 2)
}
#[test]
fn delta_36_03() {
    delta(36, 3)
}
#[test]
fn union_36_03() {
    union(36, 3)
}
#[test]
fn delta_36_04() {
    delta(36, 4)
}
#[test]
fn union_36_04() {
    union(36, 4)
}
#[test]
fn delta_36_05() {
    delta(36, 5)
}
#[test]
fn union_36_05() {
    union(36, 5)
}
#[test]
fn delta_36_06() {
    delta(36, 6)
}
#[test]
fn union_36_06() {
    union(36, 6)
}
#[test]
fn delta_36_07() {
    delta(36, 7)
}
#[test]
fn union_36_07() {
    union(36, 7)
}
#[test]
fn delta_36_08() {
    delta(36, 8)
}
#[test]
fn union_36_08() {
    union(36, 8)
}
#[test]
fn delta_36_09() {
    delta(36, 9)
}
#[test]
fn union_36_09() {
    union(36, 9)
}
#[test]
fn delta_36_10() {
    delta(36, 10)
}
#[test]
fn union_36_10() {
    union(36, 10)
}
#[test]
fn delta_36_11() {
    delta(36, 11)
}
#[test]
fn union_36_11() {
    union(36, 11)
}
#[test]
fn delta_36_12() {
    delta(36, 12)
}
#[test]
fn union_36_12() {
    union(36, 12)
}
#[test]
fn delta_36_13() {
    delta(36, 13)
}
#[test]
fn union_36_13() {
    union(36, 13)
}
#[test]
fn delta_36_14() {
    delta(36, 14)
}
#[test]
fn union_36_14() {
    union(36, 14)
}
#[test]
fn delta_36_15() {
    delta(36, 15)
}
#[test]
fn union_36_15() {
    union(36, 15)
}
#[test]
fn delta_36_16() {
    delta(36, 16)
}
#[test]
fn union_36_16() {
    union(36, 16)
}
#[test]
fn delta_36_17() {
    delta(36, 17)
}
#[test]
fn union_36_17() {
    union(36, 17)
}
#[test]
fn delta_36_18() {
    delta(36, 18)
}
#[test]
fn union_36_18() {
    union(36, 18)
}
#[test]
fn delta_36_19() {
    delta(36, 19)
}
#[test]
fn union_36_19() {
    union(36, 19)
}
#[test]
fn delta_36_20() {
    delta(36, 20)
}
#[test]
fn union_36_20() {
    union(36, 20)
}
#[test]
fn delta_36_21() {
    delta(36, 21)
}
#[test]
fn union_36_21() {
    union(36, 21)
}
#[test]
fn delta_36_22() {
    delta(36, 22)
}
#[test]
fn union_36_22() {
    union(36, 22)
}
#[test]
fn delta_36_23() {
    delta(36, 23)
}
#[test]
fn union_36_23() {
    union(36, 23)
}
#[test]
fn delta_36_24() {
    delta(36, 24)
}
#[test]
fn union_36_24() {
    union(36, 24)
}
#[test]
fn delta_36_25() {
    delta(36, 25)
}
#[test]
fn union_36_25() {
    union(36, 25)
}
#[test]
fn delta_36_26() {
    delta(36, 26)
}
#[test]
fn union_36_26() {
    union(36, 26)
}
#[test]
fn delta_36_27() {
    delta(36, 27)
}
#[test]
fn union_36_27() {
    union(36, 27)
}
#[test]
fn delta_36_28() {
    delta(36, 28)
}
#[test]
fn union_36_28() {
    union(36, 28)
}
#[test]
fn delta_36_29() {
    delta(36, 29)
}
#[test]
fn union_36_29() {
    union(36, 29)
}
#[test]
fn delta_36_30() {
    delta(36, 30)
}
#[test]
fn union_36_30() {
    union(36, 30)
}
#[test]
fn delta_36_31() {
    delta(36, 31)
}
#[test]
fn union_36_31() {
    union(36, 31)
}
#[test]
fn delta_36_32() {
    delta(36, 32)
}
#[test]
fn union_36_32() {
    union(36, 32)
}
#[test]
fn delta_36_33() {
    delta(36, 33)
}
#[test]
fn union_36_33() {
    union(36, 33)
}
#[test]
fn delta_36_34() {
    delta(36, 34)
}
#[test]
fn union_36_34() {
    union(36, 34)
}
#[test]
fn delta_36_35() {
    delta(36, 35)
}
#[test]
fn union_36_35() {
    union(36, 35)
}
#[test]
fn delta_36_36() {
    delta(36, 36)
}
#[test]
fn union_36_36() {
    union(36, 36)
}
#[test]
fn delta_36_37() {
    delta(36, 37)
}
#[test]
fn union_36_37() {
    union(36, 37)
}
#[test]
fn delta_36_38() {
    delta(36, 38)
}
#[test]
fn union_36_38() {
    union(36, 38)
}
#[test]
fn delta_36_39() {
    delta(36, 39)
}
#[test]
fn union_36_39() {
    union(36, 39)
}
#[test]
fn delta_36_40() {
    delta(36, 40)
}
#[test]
fn union_36_40() {
    union(36, 40)
}
#[test]
fn delta_36_41() {
    delta(36, 41)
}
#[test]
fn union_36_41() {
    union(36, 41)
}
#[test]
fn delta_36_42() {
    delta(36, 42)
}
#[test]
fn union_36_42() {
    union(36, 42)
}
#[test]
fn delta_36_43() {
    delta(36, 43)
}
#[test]
fn union_36_43() {
    union(36, 43)
}
#[test]
fn delta_36_44() {
    delta(36, 44)
}
#[test]
fn union_36_44() {
    union(36, 44)
}
#[test]
fn delta_36_45() {
    delta(36, 45)
}
#[test]
fn union_36_45() {
    union(36, 45)
}
#[test]
fn delta_36_46() {
    delta(36, 46)
}
#[test]
fn union_36_46() {
    union(36, 46)
}
#[test]
fn delta_36_47() {
    delta(36, 47)
}
#[test]
fn union_36_47() {
    union(36, 47)
}
#[test]
fn delta_36_48() {
    delta(36, 48)
}
#[test]
fn union_36_48() {
    union(36, 48)
}
#[test]
fn delta_36_49() {
    delta(36, 49)
}
#[test]
fn union_36_49() {
    union(36, 49)
}
#[test]
fn delta_36_50() {
    delta(36, 50)
}
#[test]
fn union_36_50() {
    union(36, 50)
}
#[test]
fn delta_36_51() {
    delta(36, 51)
}
#[test]
fn union_36_51() {
    union(36, 51)
}
#[test]
fn delta_36_52() {
    delta(36, 52)
}
#[test]
fn union_36_52() {
    union(36, 52)
}
#[test]
fn delta_36_53() {
    delta(36, 53)
}
#[test]
fn union_36_53() {
    union(36, 53)
}
#[test]
fn delta_36_54() {
    delta(36, 54)
}
#[test]
fn union_36_54() {
    union(36, 54)
}
#[test]
fn delta_36_55() {
    delta(36, 55)
}
#[test]
fn union_36_55() {
    union(36, 55)
}
#[test]
fn delta_36_56() {
    delta(36, 56)
}
#[test]
fn union_36_56() {
    union(36, 56)
}
#[test]
fn delta_36_57() {
    delta(36, 57)
}
#[test]
fn union_36_57() {
    union(36, 57)
}
#[test]
fn delta_36_58() {
    delta(36, 58)
}
#[test]
fn union_36_58() {
    union(36, 58)
}
#[test]
fn delta_36_59() {
    delta(36, 59)
}
#[test]
fn union_36_59() {
    union(36, 59)
}
#[test]
fn delta_36_60() {
    delta(36, 60)
}
#[test]
fn union_36_60() {
    union(36, 60)
}
#[test]
fn delta_36_61() {
    delta(36, 61)
}
#[test]
fn union_36_61() {
    union(36, 61)
}
#[test]
fn delta_36_62() {
    delta(36, 62)
}
#[test]
fn union_36_62() {
    union(36, 62)
}
#[test]
fn delta_36_63() {
    delta(36, 63)
}
#[test]
fn union_36_63() {
    union(36, 63)
}
#[test]
fn delta_37_00() {
    delta(37, 0)
}
#[test]
fn union_37_00() {
    union(37, 0)
}
#[test]
fn delta_37_01() {
    delta(37, 1)
}
#[test]
fn union_37_01() {
    union(37, 1)
}
#[test]
fn delta_37_02() {
    delta(37, 2)
}
#[test]
fn union_37_02() {
    union(37, 2)
}
#[test]
fn delta_37_03() {
    delta(37, 3)
}
#[test]
fn union_37_03() {
    union(37, 3)
}
#[test]
fn delta_37_04() {
    delta(37, 4)
}
#[test]
fn union_37_04() {
    union(37, 4)
}
#[test]
fn delta_37_05() {
    delta(37, 5)
}
#[test]
fn union_37_05() {
    union(37, 5)
}
#[test]
fn delta_37_06() {
    delta(37, 6)
}
#[test]
fn union_37_06() {
    union(37, 6)
}
#[test]
fn delta_37_07() {
    delta(37, 7)
}
#[test]
fn union_37_07() {
    union(37, 7)
}
#[test]
fn delta_37_08() {
    delta(37, 8)
}
#[test]
fn union_37_08() {
    union(37, 8)
}
#[test]
fn delta_37_09() {
    delta(37, 9)
}
#[test]
fn union_37_09() {
    union(37, 9)
}
#[test]
fn delta_37_10() {
    delta(37, 10)
}
#[test]
fn union_37_10() {
    union(37, 10)
}
#[test]
fn delta_37_11() {
    delta(37, 11)
}
#[test]
fn union_37_11() {
    union(37, 11)
}
#[test]
fn delta_37_12() {
    delta(37, 12)
}
#[test]
fn union_37_12() {
    union(37, 12)
}
#[test]
fn delta_37_13() {
    delta(37, 13)
}
#[test]
fn union_37_13() {
    union(37, 13)
}
#[test]
fn delta_37_14() {
    delta(37, 14)
}
#[test]
fn union_37_14() {
    union(37, 14)
}
#[test]
fn delta_37_15() {
    delta(37, 15)
}
#[test]
fn union_37_15() {
    union(37, 15)
}
#[test]
fn delta_37_16() {
    delta(37, 16)
}
#[test]
fn union_37_16() {
    union(37, 16)
}
#[test]
fn delta_37_17() {
    delta(37, 17)
}
#[test]
fn union_37_17() {
    union(37, 17)
}
#[test]
fn delta_37_18() {
    delta(37, 18)
}
#[test]
fn union_37_18() {
    union(37, 18)
}
#[test]
fn delta_37_19() {
    delta(37, 19)
}
#[test]
fn union_37_19() {
    union(37, 19)
}
#[test]
fn delta_37_20() {
    delta(37, 20)
}
#[test]
fn union_37_20() {
    union(37, 20)
}
#[test]
fn delta_37_21() {
    delta(37, 21)
}
#[test]
fn union_37_21() {
    union(37, 21)
}
#[test]
fn delta_37_22() {
    delta(37, 22)
}
#[test]
fn union_37_22() {
    union(37, 22)
}
#[test]
fn delta_37_23() {
    delta(37, 23)
}
#[test]
fn union_37_23() {
    union(37, 23)
}
#[test]
fn delta_37_24() {
    delta(37, 24)
}
#[test]
fn union_37_24() {
    union(37, 24)
}
#[test]
fn delta_37_25() {
    delta(37, 25)
}
#[test]
fn union_37_25() {
    union(37, 25)
}
#[test]
fn delta_37_26() {
    delta(37, 26)
}
#[test]
fn union_37_26() {
    union(37, 26)
}
#[test]
fn delta_37_27() {
    delta(37, 27)
}
#[test]
fn union_37_27() {
    union(37, 27)
}
#[test]
fn delta_37_28() {
    delta(37, 28)
}
#[test]
fn union_37_28() {
    union(37, 28)
}
#[test]
fn delta_37_29() {
    delta(37, 29)
}
#[test]
fn union_37_29() {
    union(37, 29)
}
#[test]
fn delta_37_30() {
    delta(37, 30)
}
#[test]
fn union_37_30() {
    union(37, 30)
}
#[test]
fn delta_37_31() {
    delta(37, 31)
}
#[test]
fn union_37_31() {
    union(37, 31)
}
#[test]
fn delta_37_32() {
    delta(37, 32)
}
#[test]
fn union_37_32() {
    union(37, 32)
}
#[test]
fn delta_37_33() {
    delta(37, 33)
}
#[test]
fn union_37_33() {
    union(37, 33)
}
#[test]
fn delta_37_34() {
    delta(37, 34)
}
#[test]
fn union_37_34() {
    union(37, 34)
}
#[test]
fn delta_37_35() {
    delta(37, 35)
}
#[test]
fn union_37_35() {
    union(37, 35)
}
#[test]
fn delta_37_36() {
    delta(37, 36)
}
#[test]
fn union_37_36() {
    union(37, 36)
}
#[test]
fn delta_37_37() {
    delta(37, 37)
}
#[test]
fn union_37_37() {
    union(37, 37)
}
#[test]
fn delta_37_38() {
    delta(37, 38)
}
#[test]
fn union_37_38() {
    union(37, 38)
}
#[test]
fn delta_37_39() {
    delta(37, 39)
}
#[test]
fn union_37_39() {
    union(37, 39)
}
#[test]
fn delta_37_40() {
    delta(37, 40)
}
#[test]
fn union_37_40() {
    union(37, 40)
}
#[test]
fn delta_37_41() {
    delta(37, 41)
}
#[test]
fn union_37_41() {
    union(37, 41)
}
#[test]
fn delta_37_42() {
    delta(37, 42)
}
#[test]
fn union_37_42() {
    union(37, 42)
}
#[test]
fn delta_37_43() {
    delta(37, 43)
}
#[test]
fn union_37_43() {
    union(37, 43)
}
#[test]
fn delta_37_44() {
    delta(37, 44)
}
#[test]
fn union_37_44() {
    union(37, 44)
}
#[test]
fn delta_37_45() {
    delta(37, 45)
}
#[test]
fn union_37_45() {
    union(37, 45)
}
#[test]
fn delta_37_46() {
    delta(37, 46)
}
#[test]
fn union_37_46() {
    union(37, 46)
}
#[test]
fn delta_37_47() {
    delta(37, 47)
}
#[test]
fn union_37_47() {
    union(37, 47)
}
#[test]
fn delta_37_48() {
    delta(37, 48)
}
#[test]
fn union_37_48() {
    union(37, 48)
}
#[test]
fn delta_37_49() {
    delta(37, 49)
}
#[test]
fn union_37_49() {
    union(37, 49)
}
#[test]
fn delta_37_50() {
    delta(37, 50)
}
#[test]
fn union_37_50() {
    union(37, 50)
}
#[test]
fn delta_37_51() {
    delta(37, 51)
}
#[test]
fn union_37_51() {
    union(37, 51)
}
#[test]
fn delta_37_52() {
    delta(37, 52)
}
#[test]
fn union_37_52() {
    union(37, 52)
}
#[test]
fn delta_37_53() {
    delta(37, 53)
}
#[test]
fn union_37_53() {
    union(37, 53)
}
#[test]
fn delta_37_54() {
    delta(37, 54)
}
#[test]
fn union_37_54() {
    union(37, 54)
}
#[test]
fn delta_37_55() {
    delta(37, 55)
}
#[test]
fn union_37_55() {
    union(37, 55)
}
#[test]
fn delta_37_56() {
    delta(37, 56)
}
#[test]
fn union_37_56() {
    union(37, 56)
}
#[test]
fn delta_37_57() {
    delta(37, 57)
}
#[test]
fn union_37_57() {
    union(37, 57)
}
#[test]
fn delta_37_58() {
    delta(37, 58)
}
#[test]
fn union_37_58() {
    union(37, 58)
}
#[test]
fn delta_37_59() {
    delta(37, 59)
}
#[test]
fn union_37_59() {
    union(37, 59)
}
#[test]
fn delta_37_60() {
    delta(37, 60)
}
#[test]
fn union_37_60() {
    union(37, 60)
}
#[test]
fn delta_37_61() {
    delta(37, 61)
}
#[test]
fn union_37_61() {
    union(37, 61)
}
#[test]
fn delta_37_62() {
    delta(37, 62)
}
#[test]
fn union_37_62() {
    union(37, 62)
}
#[test]
fn delta_37_63() {
    delta(37, 63)
}
#[test]
fn union_37_63() {
    union(37, 63)
}
#[test]
fn delta_38_00() {
    delta(38, 0)
}
#[test]
fn union_38_00() {
    union(38, 0)
}
#[test]
fn delta_38_01() {
    delta(38, 1)
}
#[test]
fn union_38_01() {
    union(38, 1)
}
#[test]
fn delta_38_02() {
    delta(38, 2)
}
#[test]
fn union_38_02() {
    union(38, 2)
}
#[test]
fn delta_38_03() {
    delta(38, 3)
}
#[test]
fn union_38_03() {
    union(38, 3)
}
#[test]
fn delta_38_04() {
    delta(38, 4)
}
#[test]
fn union_38_04() {
    union(38, 4)
}
#[test]
fn delta_38_05() {
    delta(38, 5)
}
#[test]
fn union_38_05() {
    union(38, 5)
}
#[test]
fn delta_38_06() {
    delta(38, 6)
}
#[test]
fn union_38_06() {
    union(38, 6)
}
#[test]
fn delta_38_07() {
    delta(38, 7)
}
#[test]
fn union_38_07() {
    union(38, 7)
}
#[test]
fn delta_38_08() {
    delta(38, 8)
}
#[test]
fn union_38_08() {
    union(38, 8)
}
#[test]
fn delta_38_09() {
    delta(38, 9)
}
#[test]
fn union_38_09() {
    union(38, 9)
}
#[test]
fn delta_38_10() {
    delta(38, 10)
}
#[test]
fn union_38_10() {
    union(38, 10)
}
#[test]
fn delta_38_11() {
    delta(38, 11)
}
#[test]
fn union_38_11() {
    union(38, 11)
}
#[test]
fn delta_38_12() {
    delta(38, 12)
}
#[test]
fn union_38_12() {
    union(38, 12)
}
#[test]
fn delta_38_13() {
    delta(38, 13)
}
#[test]
fn union_38_13() {
    union(38, 13)
}
#[test]
fn delta_38_14() {
    delta(38, 14)
}
#[test]
fn union_38_14() {
    union(38, 14)
}
#[test]
fn delta_38_15() {
    delta(38, 15)
}
#[test]
fn union_38_15() {
    union(38, 15)
}
#[test]
fn delta_38_16() {
    delta(38, 16)
}
#[test]
fn union_38_16() {
    union(38, 16)
}
#[test]
fn delta_38_17() {
    delta(38, 17)
}
#[test]
fn union_38_17() {
    union(38, 17)
}
#[test]
fn delta_38_18() {
    delta(38, 18)
}
#[test]
fn union_38_18() {
    union(38, 18)
}
#[test]
fn delta_38_19() {
    delta(38, 19)
}
#[test]
fn union_38_19() {
    union(38, 19)
}
#[test]
fn delta_38_20() {
    delta(38, 20)
}
#[test]
fn union_38_20() {
    union(38, 20)
}
#[test]
fn delta_38_21() {
    delta(38, 21)
}
#[test]
fn union_38_21() {
    union(38, 21)
}
#[test]
fn delta_38_22() {
    delta(38, 22)
}
#[test]
fn union_38_22() {
    union(38, 22)
}
#[test]
fn delta_38_23() {
    delta(38, 23)
}
#[test]
fn union_38_23() {
    union(38, 23)
}
#[test]
fn delta_38_24() {
    delta(38, 24)
}
#[test]
fn union_38_24() {
    union(38, 24)
}
#[test]
fn delta_38_25() {
    delta(38, 25)
}
#[test]
fn union_38_25() {
    union(38, 25)
}
#[test]
fn delta_38_26() {
    delta(38, 26)
}
#[test]
fn union_38_26() {
    union(38, 26)
}
#[test]
fn delta_38_27() {
    delta(38, 27)
}
#[test]
fn union_38_27() {
    union(38, 27)
}
#[test]
fn delta_38_28() {
    delta(38, 28)
}
#[test]
fn union_38_28() {
    union(38, 28)
}
#[test]
fn delta_38_29() {
    delta(38, 29)
}
#[test]
fn union_38_29() {
    union(38, 29)
}
#[test]
fn delta_38_30() {
    delta(38, 30)
}
#[test]
fn union_38_30() {
    union(38, 30)
}
#[test]
fn delta_38_31() {
    delta(38, 31)
}
#[test]
fn union_38_31() {
    union(38, 31)
}
#[test]
fn delta_38_32() {
    delta(38, 32)
}
#[test]
fn union_38_32() {
    union(38, 32)
}
#[test]
fn delta_38_33() {
    delta(38, 33)
}
#[test]
fn union_38_33() {
    union(38, 33)
}
#[test]
fn delta_38_34() {
    delta(38, 34)
}
#[test]
fn union_38_34() {
    union(38, 34)
}
#[test]
fn delta_38_35() {
    delta(38, 35)
}
#[test]
fn union_38_35() {
    union(38, 35)
}
#[test]
fn delta_38_36() {
    delta(38, 36)
}
#[test]
fn union_38_36() {
    union(38, 36)
}
#[test]
fn delta_38_37() {
    delta(38, 37)
}
#[test]
fn union_38_37() {
    union(38, 37)
}
#[test]
fn delta_38_38() {
    delta(38, 38)
}
#[test]
fn union_38_38() {
    union(38, 38)
}
#[test]
fn delta_38_39() {
    delta(38, 39)
}
#[test]
fn union_38_39() {
    union(38, 39)
}
#[test]
fn delta_38_40() {
    delta(38, 40)
}
#[test]
fn union_38_40() {
    union(38, 40)
}
#[test]
fn delta_38_41() {
    delta(38, 41)
}
#[test]
fn union_38_41() {
    union(38, 41)
}
#[test]
fn delta_38_42() {
    delta(38, 42)
}
#[test]
fn union_38_42() {
    union(38, 42)
}
#[test]
fn delta_38_43() {
    delta(38, 43)
}
#[test]
fn union_38_43() {
    union(38, 43)
}
#[test]
fn delta_38_44() {
    delta(38, 44)
}
#[test]
fn union_38_44() {
    union(38, 44)
}
#[test]
fn delta_38_45() {
    delta(38, 45)
}
#[test]
fn union_38_45() {
    union(38, 45)
}
#[test]
fn delta_38_46() {
    delta(38, 46)
}
#[test]
fn union_38_46() {
    union(38, 46)
}
#[test]
fn delta_38_47() {
    delta(38, 47)
}
#[test]
fn union_38_47() {
    union(38, 47)
}
#[test]
fn delta_38_48() {
    delta(38, 48)
}
#[test]
fn union_38_48() {
    union(38, 48)
}
#[test]
fn delta_38_49() {
    delta(38, 49)
}
#[test]
fn union_38_49() {
    union(38, 49)
}
#[test]
fn delta_38_50() {
    delta(38, 50)
}
#[test]
fn union_38_50() {
    union(38, 50)
}
#[test]
fn delta_38_51() {
    delta(38, 51)
}
#[test]
fn union_38_51() {
    union(38, 51)
}
#[test]
fn delta_38_52() {
    delta(38, 52)
}
#[test]
fn union_38_52() {
    union(38, 52)
}
#[test]
fn delta_38_53() {
    delta(38, 53)
}
#[test]
fn union_38_53() {
    union(38, 53)
}
#[test]
fn delta_38_54() {
    delta(38, 54)
}
#[test]
fn union_38_54() {
    union(38, 54)
}
#[test]
fn delta_38_55() {
    delta(38, 55)
}
#[test]
fn union_38_55() {
    union(38, 55)
}
#[test]
fn delta_38_56() {
    delta(38, 56)
}
#[test]
fn union_38_56() {
    union(38, 56)
}
#[test]
fn delta_38_57() {
    delta(38, 57)
}
#[test]
fn union_38_57() {
    union(38, 57)
}
#[test]
fn delta_38_58() {
    delta(38, 58)
}
#[test]
fn union_38_58() {
    union(38, 58)
}
#[test]
fn delta_38_59() {
    delta(38, 59)
}
#[test]
fn union_38_59() {
    union(38, 59)
}
#[test]
fn delta_38_60() {
    delta(38, 60)
}
#[test]
fn union_38_60() {
    union(38, 60)
}
#[test]
fn delta_38_61() {
    delta(38, 61)
}
#[test]
fn union_38_61() {
    union(38, 61)
}
#[test]
fn delta_38_62() {
    delta(38, 62)
}
#[test]
fn union_38_62() {
    union(38, 62)
}
#[test]
fn delta_38_63() {
    delta(38, 63)
}
#[test]
fn union_38_63() {
    union(38, 63)
}
#[test]
fn delta_39_00() {
    delta(39, 0)
}
#[test]
fn union_39_00() {
    union(39, 0)
}
#[test]
fn delta_39_01() {
    delta(39, 1)
}
#[test]
fn union_39_01() {
    union(39, 1)
}
#[test]
fn delta_39_02() {
    delta(39, 2)
}
#[test]
fn union_39_02() {
    union(39, 2)
}
#[test]
fn delta_39_03() {
    delta(39, 3)
}
#[test]
fn union_39_03() {
    union(39, 3)
}
#[test]
fn delta_39_04() {
    delta(39, 4)
}
#[test]
fn union_39_04() {
    union(39, 4)
}
#[test]
fn delta_39_05() {
    delta(39, 5)
}
#[test]
fn union_39_05() {
    union(39, 5)
}
#[test]
fn delta_39_06() {
    delta(39, 6)
}
#[test]
fn union_39_06() {
    union(39, 6)
}
#[test]
fn delta_39_07() {
    delta(39, 7)
}
#[test]
fn union_39_07() {
    union(39, 7)
}
#[test]
fn delta_39_08() {
    delta(39, 8)
}
#[test]
fn union_39_08() {
    union(39, 8)
}
#[test]
fn delta_39_09() {
    delta(39, 9)
}
#[test]
fn union_39_09() {
    union(39, 9)
}
#[test]
fn delta_39_10() {
    delta(39, 10)
}
#[test]
fn union_39_10() {
    union(39, 10)
}
#[test]
fn delta_39_11() {
    delta(39, 11)
}
#[test]
fn union_39_11() {
    union(39, 11)
}
#[test]
fn delta_39_12() {
    delta(39, 12)
}
#[test]
fn union_39_12() {
    union(39, 12)
}
#[test]
fn delta_39_13() {
    delta(39, 13)
}
#[test]
fn union_39_13() {
    union(39, 13)
}
#[test]
fn delta_39_14() {
    delta(39, 14)
}
#[test]
fn union_39_14() {
    union(39, 14)
}
#[test]
fn delta_39_15() {
    delta(39, 15)
}
#[test]
fn union_39_15() {
    union(39, 15)
}
#[test]
fn delta_39_16() {
    delta(39, 16)
}
#[test]
fn union_39_16() {
    union(39, 16)
}
#[test]
fn delta_39_17() {
    delta(39, 17)
}
#[test]
fn union_39_17() {
    union(39, 17)
}
#[test]
fn delta_39_18() {
    delta(39, 18)
}
#[test]
fn union_39_18() {
    union(39, 18)
}
#[test]
fn delta_39_19() {
    delta(39, 19)
}
#[test]
fn union_39_19() {
    union(39, 19)
}
#[test]
fn delta_39_20() {
    delta(39, 20)
}
#[test]
fn union_39_20() {
    union(39, 20)
}
#[test]
fn delta_39_21() {
    delta(39, 21)
}
#[test]
fn union_39_21() {
    union(39, 21)
}
#[test]
fn delta_39_22() {
    delta(39, 22)
}
#[test]
fn union_39_22() {
    union(39, 22)
}
#[test]
fn delta_39_23() {
    delta(39, 23)
}
#[test]
fn union_39_23() {
    union(39, 23)
}
#[test]
fn delta_39_24() {
    delta(39, 24)
}
#[test]
fn union_39_24() {
    union(39, 24)
}
#[test]
fn delta_39_25() {
    delta(39, 25)
}
#[test]
fn union_39_25() {
    union(39, 25)
}
#[test]
fn delta_39_26() {
    delta(39, 26)
}
#[test]
fn union_39_26() {
    union(39, 26)
}
#[test]
fn delta_39_27() {
    delta(39, 27)
}
#[test]
fn union_39_27() {
    union(39, 27)
}
#[test]
fn delta_39_28() {
    delta(39, 28)
}
#[test]
fn union_39_28() {
    union(39, 28)
}
#[test]
fn delta_39_29() {
    delta(39, 29)
}
#[test]
fn union_39_29() {
    union(39, 29)
}
#[test]
fn delta_39_30() {
    delta(39, 30)
}
#[test]
fn union_39_30() {
    union(39, 30)
}
#[test]
fn delta_39_31() {
    delta(39, 31)
}
#[test]
fn union_39_31() {
    union(39, 31)
}
#[test]
fn delta_39_32() {
    delta(39, 32)
}
#[test]
fn union_39_32() {
    union(39, 32)
}
#[test]
fn delta_39_33() {
    delta(39, 33)
}
#[test]
fn union_39_33() {
    union(39, 33)
}
#[test]
fn delta_39_34() {
    delta(39, 34)
}
#[test]
fn union_39_34() {
    union(39, 34)
}
#[test]
fn delta_39_35() {
    delta(39, 35)
}
#[test]
fn union_39_35() {
    union(39, 35)
}
#[test]
fn delta_39_36() {
    delta(39, 36)
}
#[test]
fn union_39_36() {
    union(39, 36)
}
#[test]
fn delta_39_37() {
    delta(39, 37)
}
#[test]
fn union_39_37() {
    union(39, 37)
}
#[test]
fn delta_39_38() {
    delta(39, 38)
}
#[test]
fn union_39_38() {
    union(39, 38)
}
#[test]
fn delta_39_39() {
    delta(39, 39)
}
#[test]
fn union_39_39() {
    union(39, 39)
}
#[test]
fn delta_39_40() {
    delta(39, 40)
}
#[test]
fn union_39_40() {
    union(39, 40)
}
#[test]
fn delta_39_41() {
    delta(39, 41)
}
#[test]
fn union_39_41() {
    union(39, 41)
}
#[test]
fn delta_39_42() {
    delta(39, 42)
}
#[test]
fn union_39_42() {
    union(39, 42)
}
#[test]
fn delta_39_43() {
    delta(39, 43)
}
#[test]
fn union_39_43() {
    union(39, 43)
}
#[test]
fn delta_39_44() {
    delta(39, 44)
}
#[test]
fn union_39_44() {
    union(39, 44)
}
#[test]
fn delta_39_45() {
    delta(39, 45)
}
#[test]
fn union_39_45() {
    union(39, 45)
}
#[test]
fn delta_39_46() {
    delta(39, 46)
}
#[test]
fn union_39_46() {
    union(39, 46)
}
#[test]
fn delta_39_47() {
    delta(39, 47)
}
#[test]
fn union_39_47() {
    union(39, 47)
}
#[test]
fn delta_39_48() {
    delta(39, 48)
}
#[test]
fn union_39_48() {
    union(39, 48)
}
#[test]
fn delta_39_49() {
    delta(39, 49)
}
#[test]
fn union_39_49() {
    union(39, 49)
}
#[test]
fn delta_39_50() {
    delta(39, 50)
}
#[test]
fn union_39_50() {
    union(39, 50)
}
#[test]
fn delta_39_51() {
    delta(39, 51)
}
#[test]
fn union_39_51() {
    union(39, 51)
}
#[test]
fn delta_39_52() {
    delta(39, 52)
}
#[test]
fn union_39_52() {
    union(39, 52)
}
#[test]
fn delta_39_53() {
    delta(39, 53)
}
#[test]
fn union_39_53() {
    union(39, 53)
}
#[test]
fn delta_39_54() {
    delta(39, 54)
}
#[test]
fn union_39_54() {
    union(39, 54)
}
#[test]
fn delta_39_55() {
    delta(39, 55)
}
#[test]
fn union_39_55() {
    union(39, 55)
}
#[test]
fn delta_39_56() {
    delta(39, 56)
}
#[test]
fn union_39_56() {
    union(39, 56)
}
#[test]
fn delta_39_57() {
    delta(39, 57)
}
#[test]
fn union_39_57() {
    union(39, 57)
}
#[test]
fn delta_39_58() {
    delta(39, 58)
}
#[test]
fn union_39_58() {
    union(39, 58)
}
#[test]
fn delta_39_59() {
    delta(39, 59)
}
#[test]
fn union_39_59() {
    union(39, 59)
}
#[test]
fn delta_39_60() {
    delta(39, 60)
}
#[test]
fn union_39_60() {
    union(39, 60)
}
#[test]
fn delta_39_61() {
    delta(39, 61)
}
#[test]
fn union_39_61() {
    union(39, 61)
}
#[test]
fn delta_39_62() {
    delta(39, 62)
}
#[test]
fn union_39_62() {
    union(39, 62)
}
#[test]
fn delta_39_63() {
    delta(39, 63)
}
#[test]
fn union_39_63() {
    union(39, 63)
}
#[test]
fn delta_40_00() {
    delta(40, 0)
}
#[test]
fn union_40_00() {
    union(40, 0)
}
#[test]
fn delta_40_01() {
    delta(40, 1)
}
#[test]
fn union_40_01() {
    union(40, 1)
}
#[test]
fn delta_40_02() {
    delta(40, 2)
}
#[test]
fn union_40_02() {
    union(40, 2)
}
#[test]
fn delta_40_03() {
    delta(40, 3)
}
#[test]
fn union_40_03() {
    union(40, 3)
}
#[test]
fn delta_40_04() {
    delta(40, 4)
}
#[test]
fn union_40_04() {
    union(40, 4)
}
#[test]
fn delta_40_05() {
    delta(40, 5)
}
#[test]
fn union_40_05() {
    union(40, 5)
}
#[test]
fn delta_40_06() {
    delta(40, 6)
}
#[test]
fn union_40_06() {
    union(40, 6)
}
#[test]
fn delta_40_07() {
    delta(40, 7)
}
#[test]
fn union_40_07() {
    union(40, 7)
}
#[test]
fn delta_40_08() {
    delta(40, 8)
}
#[test]
fn union_40_08() {
    union(40, 8)
}
#[test]
fn delta_40_09() {
    delta(40, 9)
}
#[test]
fn union_40_09() {
    union(40, 9)
}
#[test]
fn delta_40_10() {
    delta(40, 10)
}
#[test]
fn union_40_10() {
    union(40, 10)
}
#[test]
fn delta_40_11() {
    delta(40, 11)
}
#[test]
fn union_40_11() {
    union(40, 11)
}
#[test]
fn delta_40_12() {
    delta(40, 12)
}
#[test]
fn union_40_12() {
    union(40, 12)
}
#[test]
fn delta_40_13() {
    delta(40, 13)
}
#[test]
fn union_40_13() {
    union(40, 13)
}
#[test]
fn delta_40_14() {
    delta(40, 14)
}
#[test]
fn union_40_14() {
    union(40, 14)
}
#[test]
fn delta_40_15() {
    delta(40, 15)
}
#[test]
fn union_40_15() {
    union(40, 15)
}
#[test]
fn delta_40_16() {
    delta(40, 16)
}
#[test]
fn union_40_16() {
    union(40, 16)
}
#[test]
fn delta_40_17() {
    delta(40, 17)
}
#[test]
fn union_40_17() {
    union(40, 17)
}
#[test]
fn delta_40_18() {
    delta(40, 18)
}
#[test]
fn union_40_18() {
    union(40, 18)
}
#[test]
fn delta_40_19() {
    delta(40, 19)
}
#[test]
fn union_40_19() {
    union(40, 19)
}
#[test]
fn delta_40_20() {
    delta(40, 20)
}
#[test]
fn union_40_20() {
    union(40, 20)
}
#[test]
fn delta_40_21() {
    delta(40, 21)
}
#[test]
fn union_40_21() {
    union(40, 21)
}
#[test]
fn delta_40_22() {
    delta(40, 22)
}
#[test]
fn union_40_22() {
    union(40, 22)
}
#[test]
fn delta_40_23() {
    delta(40, 23)
}
#[test]
fn union_40_23() {
    union(40, 23)
}
#[test]
fn delta_40_24() {
    delta(40, 24)
}
#[test]
fn union_40_24() {
    union(40, 24)
}
#[test]
fn delta_40_25() {
    delta(40, 25)
}
#[test]
fn union_40_25() {
    union(40, 25)
}
#[test]
fn delta_40_26() {
    delta(40, 26)
}
#[test]
fn union_40_26() {
    union(40, 26)
}
#[test]
fn delta_40_27() {
    delta(40, 27)
}
#[test]
fn union_40_27() {
    union(40, 27)
}
#[test]
fn delta_40_28() {
    delta(40, 28)
}
#[test]
fn union_40_28() {
    union(40, 28)
}
#[test]
fn delta_40_29() {
    delta(40, 29)
}
#[test]
fn union_40_29() {
    union(40, 29)
}
#[test]
fn delta_40_30() {
    delta(40, 30)
}
#[test]
fn union_40_30() {
    union(40, 30)
}
#[test]
fn delta_40_31() {
    delta(40, 31)
}
#[test]
fn union_40_31() {
    union(40, 31)
}
#[test]
fn delta_40_32() {
    delta(40, 32)
}
#[test]
fn union_40_32() {
    union(40, 32)
}
#[test]
fn delta_40_33() {
    delta(40, 33)
}
#[test]
fn union_40_33() {
    union(40, 33)
}
#[test]
fn delta_40_34() {
    delta(40, 34)
}
#[test]
fn union_40_34() {
    union(40, 34)
}
#[test]
fn delta_40_35() {
    delta(40, 35)
}
#[test]
fn union_40_35() {
    union(40, 35)
}
#[test]
fn delta_40_36() {
    delta(40, 36)
}
#[test]
fn union_40_36() {
    union(40, 36)
}
#[test]
fn delta_40_37() {
    delta(40, 37)
}
#[test]
fn union_40_37() {
    union(40, 37)
}
#[test]
fn delta_40_38() {
    delta(40, 38)
}
#[test]
fn union_40_38() {
    union(40, 38)
}
#[test]
fn delta_40_39() {
    delta(40, 39)
}
#[test]
fn union_40_39() {
    union(40, 39)
}
#[test]
fn delta_40_40() {
    delta(40, 40)
}
#[test]
fn union_40_40() {
    union(40, 40)
}
#[test]
fn delta_40_41() {
    delta(40, 41)
}
#[test]
fn union_40_41() {
    union(40, 41)
}
#[test]
fn delta_40_42() {
    delta(40, 42)
}
#[test]
fn union_40_42() {
    union(40, 42)
}
#[test]
fn delta_40_43() {
    delta(40, 43)
}
#[test]
fn union_40_43() {
    union(40, 43)
}
#[test]
fn delta_40_44() {
    delta(40, 44)
}
#[test]
fn union_40_44() {
    union(40, 44)
}
#[test]
fn delta_40_45() {
    delta(40, 45)
}
#[test]
fn union_40_45() {
    union(40, 45)
}
#[test]
fn delta_40_46() {
    delta(40, 46)
}
#[test]
fn union_40_46() {
    union(40, 46)
}
#[test]
fn delta_40_47() {
    delta(40, 47)
}
#[test]
fn union_40_47() {
    union(40, 47)
}
#[test]
fn delta_40_48() {
    delta(40, 48)
}
#[test]
fn union_40_48() {
    union(40, 48)
}
#[test]
fn delta_40_49() {
    delta(40, 49)
}
#[test]
fn union_40_49() {
    union(40, 49)
}
#[test]
fn delta_40_50() {
    delta(40, 50)
}
#[test]
fn union_40_50() {
    union(40, 50)
}
#[test]
fn delta_40_51() {
    delta(40, 51)
}
#[test]
fn union_40_51() {
    union(40, 51)
}
#[test]
fn delta_40_52() {
    delta(40, 52)
}
#[test]
fn union_40_52() {
    union(40, 52)
}
#[test]
fn delta_40_53() {
    delta(40, 53)
}
#[test]
fn union_40_53() {
    union(40, 53)
}
#[test]
fn delta_40_54() {
    delta(40, 54)
}
#[test]
fn union_40_54() {
    union(40, 54)
}
#[test]
fn delta_40_55() {
    delta(40, 55)
}
#[test]
fn union_40_55() {
    union(40, 55)
}
#[test]
fn delta_40_56() {
    delta(40, 56)
}
#[test]
fn union_40_56() {
    union(40, 56)
}
#[test]
fn delta_40_57() {
    delta(40, 57)
}
#[test]
fn union_40_57() {
    union(40, 57)
}
#[test]
fn delta_40_58() {
    delta(40, 58)
}
#[test]
fn union_40_58() {
    union(40, 58)
}
#[test]
fn delta_40_59() {
    delta(40, 59)
}
#[test]
fn union_40_59() {
    union(40, 59)
}
#[test]
fn delta_40_60() {
    delta(40, 60)
}
#[test]
fn union_40_60() {
    union(40, 60)
}
#[test]
fn delta_40_61() {
    delta(40, 61)
}
#[test]
fn union_40_61() {
    union(40, 61)
}
#[test]
fn delta_40_62() {
    delta(40, 62)
}
#[test]
fn union_40_62() {
    union(40, 62)
}
#[test]
fn delta_40_63() {
    delta(40, 63)
}
#[test]
fn union_40_63() {
    union(40, 63)
}
#[test]
fn delta_41_00() {
    delta(41, 0)
}
#[test]
fn union_41_00() {
    union(41, 0)
}
#[test]
fn delta_41_01() {
    delta(41, 1)
}
#[test]
fn union_41_01() {
    union(41, 1)
}
#[test]
fn delta_41_02() {
    delta(41, 2)
}
#[test]
fn union_41_02() {
    union(41, 2)
}
#[test]
fn delta_41_03() {
    delta(41, 3)
}
#[test]
fn union_41_03() {
    union(41, 3)
}
#[test]
fn delta_41_04() {
    delta(41, 4)
}
#[test]
fn union_41_04() {
    union(41, 4)
}
#[test]
fn delta_41_05() {
    delta(41, 5)
}
#[test]
fn union_41_05() {
    union(41, 5)
}
#[test]
fn delta_41_06() {
    delta(41, 6)
}
#[test]
fn union_41_06() {
    union(41, 6)
}
#[test]
fn delta_41_07() {
    delta(41, 7)
}
#[test]
fn union_41_07() {
    union(41, 7)
}
#[test]
fn delta_41_08() {
    delta(41, 8)
}
#[test]
fn union_41_08() {
    union(41, 8)
}
#[test]
fn delta_41_09() {
    delta(41, 9)
}
#[test]
fn union_41_09() {
    union(41, 9)
}
#[test]
fn delta_41_10() {
    delta(41, 10)
}
#[test]
fn union_41_10() {
    union(41, 10)
}
#[test]
fn delta_41_11() {
    delta(41, 11)
}
#[test]
fn union_41_11() {
    union(41, 11)
}
#[test]
fn delta_41_12() {
    delta(41, 12)
}
#[test]
fn union_41_12() {
    union(41, 12)
}
#[test]
fn delta_41_13() {
    delta(41, 13)
}
#[test]
fn union_41_13() {
    union(41, 13)
}
#[test]
fn delta_41_14() {
    delta(41, 14)
}
#[test]
fn union_41_14() {
    union(41, 14)
}
#[test]
fn delta_41_15() {
    delta(41, 15)
}
#[test]
fn union_41_15() {
    union(41, 15)
}
#[test]
fn delta_41_16() {
    delta(41, 16)
}
#[test]
fn union_41_16() {
    union(41, 16)
}
#[test]
fn delta_41_17() {
    delta(41, 17)
}
#[test]
fn union_41_17() {
    union(41, 17)
}
#[test]
fn delta_41_18() {
    delta(41, 18)
}
#[test]
fn union_41_18() {
    union(41, 18)
}
#[test]
fn delta_41_19() {
    delta(41, 19)
}
#[test]
fn union_41_19() {
    union(41, 19)
}
#[test]
fn delta_41_20() {
    delta(41, 20)
}
#[test]
fn union_41_20() {
    union(41, 20)
}
#[test]
fn delta_41_21() {
    delta(41, 21)
}
#[test]
fn union_41_21() {
    union(41, 21)
}
#[test]
fn delta_41_22() {
    delta(41, 22)
}
#[test]
fn union_41_22() {
    union(41, 22)
}
#[test]
fn delta_41_23() {
    delta(41, 23)
}
#[test]
fn union_41_23() {
    union(41, 23)
}
#[test]
fn delta_41_24() {
    delta(41, 24)
}
#[test]
fn union_41_24() {
    union(41, 24)
}
#[test]
fn delta_41_25() {
    delta(41, 25)
}
#[test]
fn union_41_25() {
    union(41, 25)
}
#[test]
fn delta_41_26() {
    delta(41, 26)
}
#[test]
fn union_41_26() {
    union(41, 26)
}
#[test]
fn delta_41_27() {
    delta(41, 27)
}
#[test]
fn union_41_27() {
    union(41, 27)
}
#[test]
fn delta_41_28() {
    delta(41, 28)
}
#[test]
fn union_41_28() {
    union(41, 28)
}
#[test]
fn delta_41_29() {
    delta(41, 29)
}
#[test]
fn union_41_29() {
    union(41, 29)
}
#[test]
fn delta_41_30() {
    delta(41, 30)
}
#[test]
fn union_41_30() {
    union(41, 30)
}
#[test]
fn delta_41_31() {
    delta(41, 31)
}
#[test]
fn union_41_31() {
    union(41, 31)
}
#[test]
fn delta_41_32() {
    delta(41, 32)
}
#[test]
fn union_41_32() {
    union(41, 32)
}
#[test]
fn delta_41_33() {
    delta(41, 33)
}
#[test]
fn union_41_33() {
    union(41, 33)
}
#[test]
fn delta_41_34() {
    delta(41, 34)
}
#[test]
fn union_41_34() {
    union(41, 34)
}
#[test]
fn delta_41_35() {
    delta(41, 35)
}
#[test]
fn union_41_35() {
    union(41, 35)
}
#[test]
fn delta_41_36() {
    delta(41, 36)
}
#[test]
fn union_41_36() {
    union(41, 36)
}
#[test]
fn delta_41_37() {
    delta(41, 37)
}
#[test]
fn union_41_37() {
    union(41, 37)
}
#[test]
fn delta_41_38() {
    delta(41, 38)
}
#[test]
fn union_41_38() {
    union(41, 38)
}
#[test]
fn delta_41_39() {
    delta(41, 39)
}
#[test]
fn union_41_39() {
    union(41, 39)
}
#[test]
fn delta_41_40() {
    delta(41, 40)
}
#[test]
fn union_41_40() {
    union(41, 40)
}
#[test]
fn delta_41_41() {
    delta(41, 41)
}
#[test]
fn union_41_41() {
    union(41, 41)
}
#[test]
fn delta_41_42() {
    delta(41, 42)
}
#[test]
fn union_41_42() {
    union(41, 42)
}
#[test]
fn delta_41_43() {
    delta(41, 43)
}
#[test]
fn union_41_43() {
    union(41, 43)
}
#[test]
fn delta_41_44() {
    delta(41, 44)
}
#[test]
fn union_41_44() {
    union(41, 44)
}
#[test]
fn delta_41_45() {
    delta(41, 45)
}
#[test]
fn union_41_45() {
    union(41, 45)
}
#[test]
fn delta_41_46() {
    delta(41, 46)
}
#[test]
fn union_41_46() {
    union(41, 46)
}
#[test]
fn delta_41_47() {
    delta(41, 47)
}
#[test]
fn union_41_47() {
    union(41, 47)
}
#[test]
fn delta_41_48() {
    delta(41, 48)
}
#[test]
fn union_41_48() {
    union(41, 48)
}
#[test]
fn delta_41_49() {
    delta(41, 49)
}
#[test]
fn union_41_49() {
    union(41, 49)
}
#[test]
fn delta_41_50() {
    delta(41, 50)
}
#[test]
fn union_41_50() {
    union(41, 50)
}
#[test]
fn delta_41_51() {
    delta(41, 51)
}
#[test]
fn union_41_51() {
    union(41, 51)
}
#[test]
fn delta_41_52() {
    delta(41, 52)
}
#[test]
fn union_41_52() {
    union(41, 52)
}
#[test]
fn delta_41_53() {
    delta(41, 53)
}
#[test]
fn union_41_53() {
    union(41, 53)
}
#[test]
fn delta_41_54() {
    delta(41, 54)
}
#[test]
fn union_41_54() {
    union(41, 54)
}
#[test]
fn delta_41_55() {
    delta(41, 55)
}
#[test]
fn union_41_55() {
    union(41, 55)
}
#[test]
fn delta_41_56() {
    delta(41, 56)
}
#[test]
fn union_41_56() {
    union(41, 56)
}
#[test]
fn delta_41_57() {
    delta(41, 57)
}
#[test]
fn union_41_57() {
    union(41, 57)
}
#[test]
fn delta_41_58() {
    delta(41, 58)
}
#[test]
fn union_41_58() {
    union(41, 58)
}
#[test]
fn delta_41_59() {
    delta(41, 59)
}
#[test]
fn union_41_59() {
    union(41, 59)
}
#[test]
fn delta_41_60() {
    delta(41, 60)
}
#[test]
fn union_41_60() {
    union(41, 60)
}
#[test]
fn delta_41_61() {
    delta(41, 61)
}
#[test]
fn union_41_61() {
    union(41, 61)
}
#[test]
fn delta_41_62() {
    delta(41, 62)
}
#[test]
fn union_41_62() {
    union(41, 62)
}
#[test]
fn delta_41_63() {
    delta(41, 63)
}
#[test]
fn union_41_63() {
    union(41, 63)
}
#[test]
fn delta_42_00() {
    delta(42, 0)
}
#[test]
fn union_42_00() {
    union(42, 0)
}
#[test]
fn delta_42_01() {
    delta(42, 1)
}
#[test]
fn union_42_01() {
    union(42, 1)
}
#[test]
fn delta_42_02() {
    delta(42, 2)
}
#[test]
fn union_42_02() {
    union(42, 2)
}
#[test]
fn delta_42_03() {
    delta(42, 3)
}
#[test]
fn union_42_03() {
    union(42, 3)
}
#[test]
fn delta_42_04() {
    delta(42, 4)
}
#[test]
fn union_42_04() {
    union(42, 4)
}
#[test]
fn delta_42_05() {
    delta(42, 5)
}
#[test]
fn union_42_05() {
    union(42, 5)
}
#[test]
fn delta_42_06() {
    delta(42, 6)
}
#[test]
fn union_42_06() {
    union(42, 6)
}
#[test]
fn delta_42_07() {
    delta(42, 7)
}
#[test]
fn union_42_07() {
    union(42, 7)
}
#[test]
fn delta_42_08() {
    delta(42, 8)
}
#[test]
fn union_42_08() {
    union(42, 8)
}
#[test]
fn delta_42_09() {
    delta(42, 9)
}
#[test]
fn union_42_09() {
    union(42, 9)
}
#[test]
fn delta_42_10() {
    delta(42, 10)
}
#[test]
fn union_42_10() {
    union(42, 10)
}
#[test]
fn delta_42_11() {
    delta(42, 11)
}
#[test]
fn union_42_11() {
    union(42, 11)
}
#[test]
fn delta_42_12() {
    delta(42, 12)
}
#[test]
fn union_42_12() {
    union(42, 12)
}
#[test]
fn delta_42_13() {
    delta(42, 13)
}
#[test]
fn union_42_13() {
    union(42, 13)
}
#[test]
fn delta_42_14() {
    delta(42, 14)
}
#[test]
fn union_42_14() {
    union(42, 14)
}
#[test]
fn delta_42_15() {
    delta(42, 15)
}
#[test]
fn union_42_15() {
    union(42, 15)
}
#[test]
fn delta_42_16() {
    delta(42, 16)
}
#[test]
fn union_42_16() {
    union(42, 16)
}
#[test]
fn delta_42_17() {
    delta(42, 17)
}
#[test]
fn union_42_17() {
    union(42, 17)
}
#[test]
fn delta_42_18() {
    delta(42, 18)
}
#[test]
fn union_42_18() {
    union(42, 18)
}
#[test]
fn delta_42_19() {
    delta(42, 19)
}
#[test]
fn union_42_19() {
    union(42, 19)
}
#[test]
fn delta_42_20() {
    delta(42, 20)
}
#[test]
fn union_42_20() {
    union(42, 20)
}
#[test]
fn delta_42_21() {
    delta(42, 21)
}
#[test]
fn union_42_21() {
    union(42, 21)
}
#[test]
fn delta_42_22() {
    delta(42, 22)
}
#[test]
fn union_42_22() {
    union(42, 22)
}
#[test]
fn delta_42_23() {
    delta(42, 23)
}
#[test]
fn union_42_23() {
    union(42, 23)
}
#[test]
fn delta_42_24() {
    delta(42, 24)
}
#[test]
fn union_42_24() {
    union(42, 24)
}
#[test]
fn delta_42_25() {
    delta(42, 25)
}
#[test]
fn union_42_25() {
    union(42, 25)
}
#[test]
fn delta_42_26() {
    delta(42, 26)
}
#[test]
fn union_42_26() {
    union(42, 26)
}
#[test]
fn delta_42_27() {
    delta(42, 27)
}
#[test]
fn union_42_27() {
    union(42, 27)
}
#[test]
fn delta_42_28() {
    delta(42, 28)
}
#[test]
fn union_42_28() {
    union(42, 28)
}
#[test]
fn delta_42_29() {
    delta(42, 29)
}
#[test]
fn union_42_29() {
    union(42, 29)
}
#[test]
fn delta_42_30() {
    delta(42, 30)
}
#[test]
fn union_42_30() {
    union(42, 30)
}
#[test]
fn delta_42_31() {
    delta(42, 31)
}
#[test]
fn union_42_31() {
    union(42, 31)
}
#[test]
fn delta_42_32() {
    delta(42, 32)
}
#[test]
fn union_42_32() {
    union(42, 32)
}
#[test]
fn delta_42_33() {
    delta(42, 33)
}
#[test]
fn union_42_33() {
    union(42, 33)
}
#[test]
fn delta_42_34() {
    delta(42, 34)
}
#[test]
fn union_42_34() {
    union(42, 34)
}
#[test]
fn delta_42_35() {
    delta(42, 35)
}
#[test]
fn union_42_35() {
    union(42, 35)
}
#[test]
fn delta_42_36() {
    delta(42, 36)
}
#[test]
fn union_42_36() {
    union(42, 36)
}
#[test]
fn delta_42_37() {
    delta(42, 37)
}
#[test]
fn union_42_37() {
    union(42, 37)
}
#[test]
fn delta_42_38() {
    delta(42, 38)
}
#[test]
fn union_42_38() {
    union(42, 38)
}
#[test]
fn delta_42_39() {
    delta(42, 39)
}
#[test]
fn union_42_39() {
    union(42, 39)
}
#[test]
fn delta_42_40() {
    delta(42, 40)
}
#[test]
fn union_42_40() {
    union(42, 40)
}
#[test]
fn delta_42_41() {
    delta(42, 41)
}
#[test]
fn union_42_41() {
    union(42, 41)
}
#[test]
fn delta_42_42() {
    delta(42, 42)
}
#[test]
fn union_42_42() {
    union(42, 42)
}
#[test]
fn delta_42_43() {
    delta(42, 43)
}
#[test]
fn union_42_43() {
    union(42, 43)
}
#[test]
fn delta_42_44() {
    delta(42, 44)
}
#[test]
fn union_42_44() {
    union(42, 44)
}
#[test]
fn delta_42_45() {
    delta(42, 45)
}
#[test]
fn union_42_45() {
    union(42, 45)
}
#[test]
fn delta_42_46() {
    delta(42, 46)
}
#[test]
fn union_42_46() {
    union(42, 46)
}
#[test]
fn delta_42_47() {
    delta(42, 47)
}
#[test]
fn union_42_47() {
    union(42, 47)
}
#[test]
fn delta_42_48() {
    delta(42, 48)
}
#[test]
fn union_42_48() {
    union(42, 48)
}
#[test]
fn delta_42_49() {
    delta(42, 49)
}
#[test]
fn union_42_49() {
    union(42, 49)
}
#[test]
fn delta_42_50() {
    delta(42, 50)
}
#[test]
fn union_42_50() {
    union(42, 50)
}
#[test]
fn delta_42_51() {
    delta(42, 51)
}
#[test]
fn union_42_51() {
    union(42, 51)
}
#[test]
fn delta_42_52() {
    delta(42, 52)
}
#[test]
fn union_42_52() {
    union(42, 52)
}
#[test]
fn delta_42_53() {
    delta(42, 53)
}
#[test]
fn union_42_53() {
    union(42, 53)
}
#[test]
fn delta_42_54() {
    delta(42, 54)
}
#[test]
fn union_42_54() {
    union(42, 54)
}
#[test]
fn delta_42_55() {
    delta(42, 55)
}
#[test]
fn union_42_55() {
    union(42, 55)
}
#[test]
fn delta_42_56() {
    delta(42, 56)
}
#[test]
fn union_42_56() {
    union(42, 56)
}
#[test]
fn delta_42_57() {
    delta(42, 57)
}
#[test]
fn union_42_57() {
    union(42, 57)
}
#[test]
fn delta_42_58() {
    delta(42, 58)
}
#[test]
fn union_42_58() {
    union(42, 58)
}
#[test]
fn delta_42_59() {
    delta(42, 59)
}
#[test]
fn union_42_59() {
    union(42, 59)
}
#[test]
fn delta_42_60() {
    delta(42, 60)
}
#[test]
fn union_42_60() {
    union(42, 60)
}
#[test]
fn delta_42_61() {
    delta(42, 61)
}
#[test]
fn union_42_61() {
    union(42, 61)
}
#[test]
fn delta_42_62() {
    delta(42, 62)
}
#[test]
fn union_42_62() {
    union(42, 62)
}
#[test]
fn delta_42_63() {
    delta(42, 63)
}
#[test]
fn union_42_63() {
    union(42, 63)
}
#[test]
fn delta_43_00() {
    delta(43, 0)
}
#[test]
fn union_43_00() {
    union(43, 0)
}
#[test]
fn delta_43_01() {
    delta(43, 1)
}
#[test]
fn union_43_01() {
    union(43, 1)
}
#[test]
fn delta_43_02() {
    delta(43, 2)
}
#[test]
fn union_43_02() {
    union(43, 2)
}
#[test]
fn delta_43_03() {
    delta(43, 3)
}
#[test]
fn union_43_03() {
    union(43, 3)
}
#[test]
fn delta_43_04() {
    delta(43, 4)
}
#[test]
fn union_43_04() {
    union(43, 4)
}
#[test]
fn delta_43_05() {
    delta(43, 5)
}
#[test]
fn union_43_05() {
    union(43, 5)
}
#[test]
fn delta_43_06() {
    delta(43, 6)
}
#[test]
fn union_43_06() {
    union(43, 6)
}
#[test]
fn delta_43_07() {
    delta(43, 7)
}
#[test]
fn union_43_07() {
    union(43, 7)
}
#[test]
fn delta_43_08() {
    delta(43, 8)
}
#[test]
fn union_43_08() {
    union(43, 8)
}
#[test]
fn delta_43_09() {
    delta(43, 9)
}
#[test]
fn union_43_09() {
    union(43, 9)
}
#[test]
fn delta_43_10() {
    delta(43, 10)
}
#[test]
fn union_43_10() {
    union(43, 10)
}
#[test]
fn delta_43_11() {
    delta(43, 11)
}
#[test]
fn union_43_11() {
    union(43, 11)
}
#[test]
fn delta_43_12() {
    delta(43, 12)
}
#[test]
fn union_43_12() {
    union(43, 12)
}
#[test]
fn delta_43_13() {
    delta(43, 13)
}
#[test]
fn union_43_13() {
    union(43, 13)
}
#[test]
fn delta_43_14() {
    delta(43, 14)
}
#[test]
fn union_43_14() {
    union(43, 14)
}
#[test]
fn delta_43_15() {
    delta(43, 15)
}
#[test]
fn union_43_15() {
    union(43, 15)
}
#[test]
fn delta_43_16() {
    delta(43, 16)
}
#[test]
fn union_43_16() {
    union(43, 16)
}
#[test]
fn delta_43_17() {
    delta(43, 17)
}
#[test]
fn union_43_17() {
    union(43, 17)
}
#[test]
fn delta_43_18() {
    delta(43, 18)
}
#[test]
fn union_43_18() {
    union(43, 18)
}
#[test]
fn delta_43_19() {
    delta(43, 19)
}
#[test]
fn union_43_19() {
    union(43, 19)
}
#[test]
fn delta_43_20() {
    delta(43, 20)
}
#[test]
fn union_43_20() {
    union(43, 20)
}
#[test]
fn delta_43_21() {
    delta(43, 21)
}
#[test]
fn union_43_21() {
    union(43, 21)
}
#[test]
fn delta_43_22() {
    delta(43, 22)
}
#[test]
fn union_43_22() {
    union(43, 22)
}
#[test]
fn delta_43_23() {
    delta(43, 23)
}
#[test]
fn union_43_23() {
    union(43, 23)
}
#[test]
fn delta_43_24() {
    delta(43, 24)
}
#[test]
fn union_43_24() {
    union(43, 24)
}
#[test]
fn delta_43_25() {
    delta(43, 25)
}
#[test]
fn union_43_25() {
    union(43, 25)
}
#[test]
fn delta_43_26() {
    delta(43, 26)
}
#[test]
fn union_43_26() {
    union(43, 26)
}
#[test]
fn delta_43_27() {
    delta(43, 27)
}
#[test]
fn union_43_27() {
    union(43, 27)
}
#[test]
fn delta_43_28() {
    delta(43, 28)
}
#[test]
fn union_43_28() {
    union(43, 28)
}
#[test]
fn delta_43_29() {
    delta(43, 29)
}
#[test]
fn union_43_29() {
    union(43, 29)
}
#[test]
fn delta_43_30() {
    delta(43, 30)
}
#[test]
fn union_43_30() {
    union(43, 30)
}
#[test]
fn delta_43_31() {
    delta(43, 31)
}
#[test]
fn union_43_31() {
    union(43, 31)
}
#[test]
fn delta_43_32() {
    delta(43, 32)
}
#[test]
fn union_43_32() {
    union(43, 32)
}
#[test]
fn delta_43_33() {
    delta(43, 33)
}
#[test]
fn union_43_33() {
    union(43, 33)
}
#[test]
fn delta_43_34() {
    delta(43, 34)
}
#[test]
fn union_43_34() {
    union(43, 34)
}
#[test]
fn delta_43_35() {
    delta(43, 35)
}
#[test]
fn union_43_35() {
    union(43, 35)
}
#[test]
fn delta_43_36() {
    delta(43, 36)
}
#[test]
fn union_43_36() {
    union(43, 36)
}
#[test]
fn delta_43_37() {
    delta(43, 37)
}
#[test]
fn union_43_37() {
    union(43, 37)
}
#[test]
fn delta_43_38() {
    delta(43, 38)
}
#[test]
fn union_43_38() {
    union(43, 38)
}
#[test]
fn delta_43_39() {
    delta(43, 39)
}
#[test]
fn union_43_39() {
    union(43, 39)
}
#[test]
fn delta_43_40() {
    delta(43, 40)
}
#[test]
fn union_43_40() {
    union(43, 40)
}
#[test]
fn delta_43_41() {
    delta(43, 41)
}
#[test]
fn union_43_41() {
    union(43, 41)
}
#[test]
fn delta_43_42() {
    delta(43, 42)
}
#[test]
fn union_43_42() {
    union(43, 42)
}
#[test]
fn delta_43_43() {
    delta(43, 43)
}
#[test]
fn union_43_43() {
    union(43, 43)
}
#[test]
fn delta_43_44() {
    delta(43, 44)
}
#[test]
fn union_43_44() {
    union(43, 44)
}
#[test]
fn delta_43_45() {
    delta(43, 45)
}
#[test]
fn union_43_45() {
    union(43, 45)
}
#[test]
fn delta_43_46() {
    delta(43, 46)
}
#[test]
fn union_43_46() {
    union(43, 46)
}
#[test]
fn delta_43_47() {
    delta(43, 47)
}
#[test]
fn union_43_47() {
    union(43, 47)
}
#[test]
fn delta_43_48() {
    delta(43, 48)
}
#[test]
fn union_43_48() {
    union(43, 48)
}
#[test]
fn delta_43_49() {
    delta(43, 49)
}
#[test]
fn union_43_49() {
    union(43, 49)
}
#[test]
fn delta_43_50() {
    delta(43, 50)
}
#[test]
fn union_43_50() {
    union(43, 50)
}
#[test]
fn delta_43_51() {
    delta(43, 51)
}
#[test]
fn union_43_51() {
    union(43, 51)
}
#[test]
fn delta_43_52() {
    delta(43, 52)
}
#[test]
fn union_43_52() {
    union(43, 52)
}
#[test]
fn delta_43_53() {
    delta(43, 53)
}
#[test]
fn union_43_53() {
    union(43, 53)
}
#[test]
fn delta_43_54() {
    delta(43, 54)
}
#[test]
fn union_43_54() {
    union(43, 54)
}
#[test]
fn delta_43_55() {
    delta(43, 55)
}
#[test]
fn union_43_55() {
    union(43, 55)
}
#[test]
fn delta_43_56() {
    delta(43, 56)
}
#[test]
fn union_43_56() {
    union(43, 56)
}
#[test]
fn delta_43_57() {
    delta(43, 57)
}
#[test]
fn union_43_57() {
    union(43, 57)
}
#[test]
fn delta_43_58() {
    delta(43, 58)
}
#[test]
fn union_43_58() {
    union(43, 58)
}
#[test]
fn delta_43_59() {
    delta(43, 59)
}
#[test]
fn union_43_59() {
    union(43, 59)
}
#[test]
fn delta_43_60() {
    delta(43, 60)
}
#[test]
fn union_43_60() {
    union(43, 60)
}
#[test]
fn delta_43_61() {
    delta(43, 61)
}
#[test]
fn union_43_61() {
    union(43, 61)
}
#[test]
fn delta_43_62() {
    delta(43, 62)
}
#[test]
fn union_43_62() {
    union(43, 62)
}
#[test]
fn delta_43_63() {
    delta(43, 63)
}
#[test]
fn union_43_63() {
    union(43, 63)
}
#[test]
fn delta_44_00() {
    delta(44, 0)
}
#[test]
fn union_44_00() {
    union(44, 0)
}
#[test]
fn delta_44_01() {
    delta(44, 1)
}
#[test]
fn union_44_01() {
    union(44, 1)
}
#[test]
fn delta_44_02() {
    delta(44, 2)
}
#[test]
fn union_44_02() {
    union(44, 2)
}
#[test]
fn delta_44_03() {
    delta(44, 3)
}
#[test]
fn union_44_03() {
    union(44, 3)
}
#[test]
fn delta_44_04() {
    delta(44, 4)
}
#[test]
fn union_44_04() {
    union(44, 4)
}
#[test]
fn delta_44_05() {
    delta(44, 5)
}
#[test]
fn union_44_05() {
    union(44, 5)
}
#[test]
fn delta_44_06() {
    delta(44, 6)
}
#[test]
fn union_44_06() {
    union(44, 6)
}
#[test]
fn delta_44_07() {
    delta(44, 7)
}
#[test]
fn union_44_07() {
    union(44, 7)
}
#[test]
fn delta_44_08() {
    delta(44, 8)
}
#[test]
fn union_44_08() {
    union(44, 8)
}
#[test]
fn delta_44_09() {
    delta(44, 9)
}
#[test]
fn union_44_09() {
    union(44, 9)
}
#[test]
fn delta_44_10() {
    delta(44, 10)
}
#[test]
fn union_44_10() {
    union(44, 10)
}
#[test]
fn delta_44_11() {
    delta(44, 11)
}
#[test]
fn union_44_11() {
    union(44, 11)
}
#[test]
fn delta_44_12() {
    delta(44, 12)
}
#[test]
fn union_44_12() {
    union(44, 12)
}
#[test]
fn delta_44_13() {
    delta(44, 13)
}
#[test]
fn union_44_13() {
    union(44, 13)
}
#[test]
fn delta_44_14() {
    delta(44, 14)
}
#[test]
fn union_44_14() {
    union(44, 14)
}
#[test]
fn delta_44_15() {
    delta(44, 15)
}
#[test]
fn union_44_15() {
    union(44, 15)
}
#[test]
fn delta_44_16() {
    delta(44, 16)
}
#[test]
fn union_44_16() {
    union(44, 16)
}
#[test]
fn delta_44_17() {
    delta(44, 17)
}
#[test]
fn union_44_17() {
    union(44, 17)
}
#[test]
fn delta_44_18() {
    delta(44, 18)
}
#[test]
fn union_44_18() {
    union(44, 18)
}
#[test]
fn delta_44_19() {
    delta(44, 19)
}
#[test]
fn union_44_19() {
    union(44, 19)
}
#[test]
fn delta_44_20() {
    delta(44, 20)
}
#[test]
fn union_44_20() {
    union(44, 20)
}
#[test]
fn delta_44_21() {
    delta(44, 21)
}
#[test]
fn union_44_21() {
    union(44, 21)
}
#[test]
fn delta_44_22() {
    delta(44, 22)
}
#[test]
fn union_44_22() {
    union(44, 22)
}
#[test]
fn delta_44_23() {
    delta(44, 23)
}
#[test]
fn union_44_23() {
    union(44, 23)
}
#[test]
fn delta_44_24() {
    delta(44, 24)
}
#[test]
fn union_44_24() {
    union(44, 24)
}
#[test]
fn delta_44_25() {
    delta(44, 25)
}
#[test]
fn union_44_25() {
    union(44, 25)
}
#[test]
fn delta_44_26() {
    delta(44, 26)
}
#[test]
fn union_44_26() {
    union(44, 26)
}
#[test]
fn delta_44_27() {
    delta(44, 27)
}
#[test]
fn union_44_27() {
    union(44, 27)
}
#[test]
fn delta_44_28() {
    delta(44, 28)
}
#[test]
fn union_44_28() {
    union(44, 28)
}
#[test]
fn delta_44_29() {
    delta(44, 29)
}
#[test]
fn union_44_29() {
    union(44, 29)
}
#[test]
fn delta_44_30() {
    delta(44, 30)
}
#[test]
fn union_44_30() {
    union(44, 30)
}
#[test]
fn delta_44_31() {
    delta(44, 31)
}
#[test]
fn union_44_31() {
    union(44, 31)
}
#[test]
fn delta_44_32() {
    delta(44, 32)
}
#[test]
fn union_44_32() {
    union(44, 32)
}
#[test]
fn delta_44_33() {
    delta(44, 33)
}
#[test]
fn union_44_33() {
    union(44, 33)
}
#[test]
fn delta_44_34() {
    delta(44, 34)
}
#[test]
fn union_44_34() {
    union(44, 34)
}
#[test]
fn delta_44_35() {
    delta(44, 35)
}
#[test]
fn union_44_35() {
    union(44, 35)
}
#[test]
fn delta_44_36() {
    delta(44, 36)
}
#[test]
fn union_44_36() {
    union(44, 36)
}
#[test]
fn delta_44_37() {
    delta(44, 37)
}
#[test]
fn union_44_37() {
    union(44, 37)
}
#[test]
fn delta_44_38() {
    delta(44, 38)
}
#[test]
fn union_44_38() {
    union(44, 38)
}
#[test]
fn delta_44_39() {
    delta(44, 39)
}
#[test]
fn union_44_39() {
    union(44, 39)
}
#[test]
fn delta_44_40() {
    delta(44, 40)
}
#[test]
fn union_44_40() {
    union(44, 40)
}
#[test]
fn delta_44_41() {
    delta(44, 41)
}
#[test]
fn union_44_41() {
    union(44, 41)
}
#[test]
fn delta_44_42() {
    delta(44, 42)
}
#[test]
fn union_44_42() {
    union(44, 42)
}
#[test]
fn delta_44_43() {
    delta(44, 43)
}
#[test]
fn union_44_43() {
    union(44, 43)
}
#[test]
fn delta_44_44() {
    delta(44, 44)
}
#[test]
fn union_44_44() {
    union(44, 44)
}
#[test]
fn delta_44_45() {
    delta(44, 45)
}
#[test]
fn union_44_45() {
    union(44, 45)
}
#[test]
fn delta_44_46() {
    delta(44, 46)
}
#[test]
fn union_44_46() {
    union(44, 46)
}
#[test]
fn delta_44_47() {
    delta(44, 47)
}
#[test]
fn union_44_47() {
    union(44, 47)
}
#[test]
fn delta_44_48() {
    delta(44, 48)
}
#[test]
fn union_44_48() {
    union(44, 48)
}
#[test]
fn delta_44_49() {
    delta(44, 49)
}
#[test]
fn union_44_49() {
    union(44, 49)
}
#[test]
fn delta_44_50() {
    delta(44, 50)
}
#[test]
fn union_44_50() {
    union(44, 50)
}
#[test]
fn delta_44_51() {
    delta(44, 51)
}
#[test]
fn union_44_51() {
    union(44, 51)
}
#[test]
fn delta_44_52() {
    delta(44, 52)
}
#[test]
fn union_44_52() {
    union(44, 52)
}
#[test]
fn delta_44_53() {
    delta(44, 53)
}
#[test]
fn union_44_53() {
    union(44, 53)
}
#[test]
fn delta_44_54() {
    delta(44, 54)
}
#[test]
fn union_44_54() {
    union(44, 54)
}
#[test]
fn delta_44_55() {
    delta(44, 55)
}
#[test]
fn union_44_55() {
    union(44, 55)
}
#[test]
fn delta_44_56() {
    delta(44, 56)
}
#[test]
fn union_44_56() {
    union(44, 56)
}
#[test]
fn delta_44_57() {
    delta(44, 57)
}
#[test]
fn union_44_57() {
    union(44, 57)
}
#[test]
fn delta_44_58() {
    delta(44, 58)
}
#[test]
fn union_44_58() {
    union(44, 58)
}
#[test]
fn delta_44_59() {
    delta(44, 59)
}
#[test]
fn union_44_59() {
    union(44, 59)
}
#[test]
fn delta_44_60() {
    delta(44, 60)
}
#[test]
fn union_44_60() {
    union(44, 60)
}
#[test]
fn delta_44_61() {
    delta(44, 61)
}
#[test]
fn union_44_61() {
    union(44, 61)
}
#[test]
fn delta_44_62() {
    delta(44, 62)
}
#[test]
fn union_44_62() {
    union(44, 62)
}
#[test]
fn delta_44_63() {
    delta(44, 63)
}
#[test]
fn union_44_63() {
    union(44, 63)
}
#[test]
fn delta_45_00() {
    delta(45, 0)
}
#[test]
fn union_45_00() {
    union(45, 0)
}
#[test]
fn delta_45_01() {
    delta(45, 1)
}
#[test]
fn union_45_01() {
    union(45, 1)
}
#[test]
fn delta_45_02() {
    delta(45, 2)
}
#[test]
fn union_45_02() {
    union(45, 2)
}
#[test]
fn delta_45_03() {
    delta(45, 3)
}
#[test]
fn union_45_03() {
    union(45, 3)
}
#[test]
fn delta_45_04() {
    delta(45, 4)
}
#[test]
fn union_45_04() {
    union(45, 4)
}
#[test]
fn delta_45_05() {
    delta(45, 5)
}
#[test]
fn union_45_05() {
    union(45, 5)
}
#[test]
fn delta_45_06() {
    delta(45, 6)
}
#[test]
fn union_45_06() {
    union(45, 6)
}
#[test]
fn delta_45_07() {
    delta(45, 7)
}
#[test]
fn union_45_07() {
    union(45, 7)
}
#[test]
fn delta_45_08() {
    delta(45, 8)
}
#[test]
fn union_45_08() {
    union(45, 8)
}
#[test]
fn delta_45_09() {
    delta(45, 9)
}
#[test]
fn union_45_09() {
    union(45, 9)
}
#[test]
fn delta_45_10() {
    delta(45, 10)
}
#[test]
fn union_45_10() {
    union(45, 10)
}
#[test]
fn delta_45_11() {
    delta(45, 11)
}
#[test]
fn union_45_11() {
    union(45, 11)
}
#[test]
fn delta_45_12() {
    delta(45, 12)
}
#[test]
fn union_45_12() {
    union(45, 12)
}
#[test]
fn delta_45_13() {
    delta(45, 13)
}
#[test]
fn union_45_13() {
    union(45, 13)
}
#[test]
fn delta_45_14() {
    delta(45, 14)
}
#[test]
fn union_45_14() {
    union(45, 14)
}
#[test]
fn delta_45_15() {
    delta(45, 15)
}
#[test]
fn union_45_15() {
    union(45, 15)
}
#[test]
fn delta_45_16() {
    delta(45, 16)
}
#[test]
fn union_45_16() {
    union(45, 16)
}
#[test]
fn delta_45_17() {
    delta(45, 17)
}
#[test]
fn union_45_17() {
    union(45, 17)
}
#[test]
fn delta_45_18() {
    delta(45, 18)
}
#[test]
fn union_45_18() {
    union(45, 18)
}
#[test]
fn delta_45_19() {
    delta(45, 19)
}
#[test]
fn union_45_19() {
    union(45, 19)
}
#[test]
fn delta_45_20() {
    delta(45, 20)
}
#[test]
fn union_45_20() {
    union(45, 20)
}
#[test]
fn delta_45_21() {
    delta(45, 21)
}
#[test]
fn union_45_21() {
    union(45, 21)
}
#[test]
fn delta_45_22() {
    delta(45, 22)
}
#[test]
fn union_45_22() {
    union(45, 22)
}
#[test]
fn delta_45_23() {
    delta(45, 23)
}
#[test]
fn union_45_23() {
    union(45, 23)
}
#[test]
fn delta_45_24() {
    delta(45, 24)
}
#[test]
fn union_45_24() {
    union(45, 24)
}
#[test]
fn delta_45_25() {
    delta(45, 25)
}
#[test]
fn union_45_25() {
    union(45, 25)
}
#[test]
fn delta_45_26() {
    delta(45, 26)
}
#[test]
fn union_45_26() {
    union(45, 26)
}
#[test]
fn delta_45_27() {
    delta(45, 27)
}
#[test]
fn union_45_27() {
    union(45, 27)
}
#[test]
fn delta_45_28() {
    delta(45, 28)
}
#[test]
fn union_45_28() {
    union(45, 28)
}
#[test]
fn delta_45_29() {
    delta(45, 29)
}
#[test]
fn union_45_29() {
    union(45, 29)
}
#[test]
fn delta_45_30() {
    delta(45, 30)
}
#[test]
fn union_45_30() {
    union(45, 30)
}
#[test]
fn delta_45_31() {
    delta(45, 31)
}
#[test]
fn union_45_31() {
    union(45, 31)
}
#[test]
fn delta_45_32() {
    delta(45, 32)
}
#[test]
fn union_45_32() {
    union(45, 32)
}
#[test]
fn delta_45_33() {
    delta(45, 33)
}
#[test]
fn union_45_33() {
    union(45, 33)
}
#[test]
fn delta_45_34() {
    delta(45, 34)
}
#[test]
fn union_45_34() {
    union(45, 34)
}
#[test]
fn delta_45_35() {
    delta(45, 35)
}
#[test]
fn union_45_35() {
    union(45, 35)
}
#[test]
fn delta_45_36() {
    delta(45, 36)
}
#[test]
fn union_45_36() {
    union(45, 36)
}
#[test]
fn delta_45_37() {
    delta(45, 37)
}
#[test]
fn union_45_37() {
    union(45, 37)
}
#[test]
fn delta_45_38() {
    delta(45, 38)
}
#[test]
fn union_45_38() {
    union(45, 38)
}
#[test]
fn delta_45_39() {
    delta(45, 39)
}
#[test]
fn union_45_39() {
    union(45, 39)
}
#[test]
fn delta_45_40() {
    delta(45, 40)
}
#[test]
fn union_45_40() {
    union(45, 40)
}
#[test]
fn delta_45_41() {
    delta(45, 41)
}
#[test]
fn union_45_41() {
    union(45, 41)
}
#[test]
fn delta_45_42() {
    delta(45, 42)
}
#[test]
fn union_45_42() {
    union(45, 42)
}
#[test]
fn delta_45_43() {
    delta(45, 43)
}
#[test]
fn union_45_43() {
    union(45, 43)
}
#[test]
fn delta_45_44() {
    delta(45, 44)
}
#[test]
fn union_45_44() {
    union(45, 44)
}
#[test]
fn delta_45_45() {
    delta(45, 45)
}
#[test]
fn union_45_45() {
    union(45, 45)
}
#[test]
fn delta_45_46() {
    delta(45, 46)
}
#[test]
fn union_45_46() {
    union(45, 46)
}
#[test]
fn delta_45_47() {
    delta(45, 47)
}
#[test]
fn union_45_47() {
    union(45, 47)
}
#[test]
fn delta_45_48() {
    delta(45, 48)
}
#[test]
fn union_45_48() {
    union(45, 48)
}
#[test]
fn delta_45_49() {
    delta(45, 49)
}
#[test]
fn union_45_49() {
    union(45, 49)
}
#[test]
fn delta_45_50() {
    delta(45, 50)
}
#[test]
fn union_45_50() {
    union(45, 50)
}
#[test]
fn delta_45_51() {
    delta(45, 51)
}
#[test]
fn union_45_51() {
    union(45, 51)
}
#[test]
fn delta_45_52() {
    delta(45, 52)
}
#[test]
fn union_45_52() {
    union(45, 52)
}
#[test]
fn delta_45_53() {
    delta(45, 53)
}
#[test]
fn union_45_53() {
    union(45, 53)
}
#[test]
fn delta_45_54() {
    delta(45, 54)
}
#[test]
fn union_45_54() {
    union(45, 54)
}
#[test]
fn delta_45_55() {
    delta(45, 55)
}
#[test]
fn union_45_55() {
    union(45, 55)
}
#[test]
fn delta_45_56() {
    delta(45, 56)
}
#[test]
fn union_45_56() {
    union(45, 56)
}
#[test]
fn delta_45_57() {
    delta(45, 57)
}
#[test]
fn union_45_57() {
    union(45, 57)
}
#[test]
fn delta_45_58() {
    delta(45, 58)
}
#[test]
fn union_45_58() {
    union(45, 58)
}
#[test]
fn delta_45_59() {
    delta(45, 59)
}
#[test]
fn union_45_59() {
    union(45, 59)
}
#[test]
fn delta_45_60() {
    delta(45, 60)
}
#[test]
fn union_45_60() {
    union(45, 60)
}
#[test]
fn delta_45_61() {
    delta(45, 61)
}
#[test]
fn union_45_61() {
    union(45, 61)
}
#[test]
fn delta_45_62() {
    delta(45, 62)
}
#[test]
fn union_45_62() {
    union(45, 62)
}
#[test]
fn delta_45_63() {
    delta(45, 63)
}
#[test]
fn union_45_63() {
    union(45, 63)
}
#[test]
fn delta_46_00() {
    delta(46, 0)
}
#[test]
fn union_46_00() {
    union(46, 0)
}
#[test]
fn delta_46_01() {
    delta(46, 1)
}
#[test]
fn union_46_01() {
    union(46, 1)
}
#[test]
fn delta_46_02() {
    delta(46, 2)
}
#[test]
fn union_46_02() {
    union(46, 2)
}
#[test]
fn delta_46_03() {
    delta(46, 3)
}
#[test]
fn union_46_03() {
    union(46, 3)
}
#[test]
fn delta_46_04() {
    delta(46, 4)
}
#[test]
fn union_46_04() {
    union(46, 4)
}
#[test]
fn delta_46_05() {
    delta(46, 5)
}
#[test]
fn union_46_05() {
    union(46, 5)
}
#[test]
fn delta_46_06() {
    delta(46, 6)
}
#[test]
fn union_46_06() {
    union(46, 6)
}
#[test]
fn delta_46_07() {
    delta(46, 7)
}
#[test]
fn union_46_07() {
    union(46, 7)
}
#[test]
fn delta_46_08() {
    delta(46, 8)
}
#[test]
fn union_46_08() {
    union(46, 8)
}
#[test]
fn delta_46_09() {
    delta(46, 9)
}
#[test]
fn union_46_09() {
    union(46, 9)
}
#[test]
fn delta_46_10() {
    delta(46, 10)
}
#[test]
fn union_46_10() {
    union(46, 10)
}
#[test]
fn delta_46_11() {
    delta(46, 11)
}
#[test]
fn union_46_11() {
    union(46, 11)
}
#[test]
fn delta_46_12() {
    delta(46, 12)
}
#[test]
fn union_46_12() {
    union(46, 12)
}
#[test]
fn delta_46_13() {
    delta(46, 13)
}
#[test]
fn union_46_13() {
    union(46, 13)
}
#[test]
fn delta_46_14() {
    delta(46, 14)
}
#[test]
fn union_46_14() {
    union(46, 14)
}
#[test]
fn delta_46_15() {
    delta(46, 15)
}
#[test]
fn union_46_15() {
    union(46, 15)
}
#[test]
fn delta_46_16() {
    delta(46, 16)
}
#[test]
fn union_46_16() {
    union(46, 16)
}
#[test]
fn delta_46_17() {
    delta(46, 17)
}
#[test]
fn union_46_17() {
    union(46, 17)
}
#[test]
fn delta_46_18() {
    delta(46, 18)
}
#[test]
fn union_46_18() {
    union(46, 18)
}
#[test]
fn delta_46_19() {
    delta(46, 19)
}
#[test]
fn union_46_19() {
    union(46, 19)
}
#[test]
fn delta_46_20() {
    delta(46, 20)
}
#[test]
fn union_46_20() {
    union(46, 20)
}
#[test]
fn delta_46_21() {
    delta(46, 21)
}
#[test]
fn union_46_21() {
    union(46, 21)
}
#[test]
fn delta_46_22() {
    delta(46, 22)
}
#[test]
fn union_46_22() {
    union(46, 22)
}
#[test]
fn delta_46_23() {
    delta(46, 23)
}
#[test]
fn union_46_23() {
    union(46, 23)
}
#[test]
fn delta_46_24() {
    delta(46, 24)
}
#[test]
fn union_46_24() {
    union(46, 24)
}
#[test]
fn delta_46_25() {
    delta(46, 25)
}
#[test]
fn union_46_25() {
    union(46, 25)
}
#[test]
fn delta_46_26() {
    delta(46, 26)
}
#[test]
fn union_46_26() {
    union(46, 26)
}
#[test]
fn delta_46_27() {
    delta(46, 27)
}
#[test]
fn union_46_27() {
    union(46, 27)
}
#[test]
fn delta_46_28() {
    delta(46, 28)
}
#[test]
fn union_46_28() {
    union(46, 28)
}
#[test]
fn delta_46_29() {
    delta(46, 29)
}
#[test]
fn union_46_29() {
    union(46, 29)
}
#[test]
fn delta_46_30() {
    delta(46, 30)
}
#[test]
fn union_46_30() {
    union(46, 30)
}
#[test]
fn delta_46_31() {
    delta(46, 31)
}
#[test]
fn union_46_31() {
    union(46, 31)
}
#[test]
fn delta_46_32() {
    delta(46, 32)
}
#[test]
fn union_46_32() {
    union(46, 32)
}
#[test]
fn delta_46_33() {
    delta(46, 33)
}
#[test]
fn union_46_33() {
    union(46, 33)
}
#[test]
fn delta_46_34() {
    delta(46, 34)
}
#[test]
fn union_46_34() {
    union(46, 34)
}
#[test]
fn delta_46_35() {
    delta(46, 35)
}
#[test]
fn union_46_35() {
    union(46, 35)
}
#[test]
fn delta_46_36() {
    delta(46, 36)
}
#[test]
fn union_46_36() {
    union(46, 36)
}
#[test]
fn delta_46_37() {
    delta(46, 37)
}
#[test]
fn union_46_37() {
    union(46, 37)
}
#[test]
fn delta_46_38() {
    delta(46, 38)
}
#[test]
fn union_46_38() {
    union(46, 38)
}
#[test]
fn delta_46_39() {
    delta(46, 39)
}
#[test]
fn union_46_39() {
    union(46, 39)
}
#[test]
fn delta_46_40() {
    delta(46, 40)
}
#[test]
fn union_46_40() {
    union(46, 40)
}
#[test]
fn delta_46_41() {
    delta(46, 41)
}
#[test]
fn union_46_41() {
    union(46, 41)
}
#[test]
fn delta_46_42() {
    delta(46, 42)
}
#[test]
fn union_46_42() {
    union(46, 42)
}
#[test]
fn delta_46_43() {
    delta(46, 43)
}
#[test]
fn union_46_43() {
    union(46, 43)
}
#[test]
fn delta_46_44() {
    delta(46, 44)
}
#[test]
fn union_46_44() {
    union(46, 44)
}
#[test]
fn delta_46_45() {
    delta(46, 45)
}
#[test]
fn union_46_45() {
    union(46, 45)
}
#[test]
fn delta_46_46() {
    delta(46, 46)
}
#[test]
fn union_46_46() {
    union(46, 46)
}
#[test]
fn delta_46_47() {
    delta(46, 47)
}
#[test]
fn union_46_47() {
    union(46, 47)
}
#[test]
fn delta_46_48() {
    delta(46, 48)
}
#[test]
fn union_46_48() {
    union(46, 48)
}
#[test]
fn delta_46_49() {
    delta(46, 49)
}
#[test]
fn union_46_49() {
    union(46, 49)
}
#[test]
fn delta_46_50() {
    delta(46, 50)
}
#[test]
fn union_46_50() {
    union(46, 50)
}
#[test]
fn delta_46_51() {
    delta(46, 51)
}
#[test]
fn union_46_51() {
    union(46, 51)
}
#[test]
fn delta_46_52() {
    delta(46, 52)
}
#[test]
fn union_46_52() {
    union(46, 52)
}
#[test]
fn delta_46_53() {
    delta(46, 53)
}
#[test]
fn union_46_53() {
    union(46, 53)
}
#[test]
fn delta_46_54() {
    delta(46, 54)
}
#[test]
fn union_46_54() {
    union(46, 54)
}
#[test]
fn delta_46_55() {
    delta(46, 55)
}
#[test]
fn union_46_55() {
    union(46, 55)
}
#[test]
fn delta_46_56() {
    delta(46, 56)
}
#[test]
fn union_46_56() {
    union(46, 56)
}
#[test]
fn delta_46_57() {
    delta(46, 57)
}
#[test]
fn union_46_57() {
    union(46, 57)
}
#[test]
fn delta_46_58() {
    delta(46, 58)
}
#[test]
fn union_46_58() {
    union(46, 58)
}
#[test]
fn delta_46_59() {
    delta(46, 59)
}
#[test]
fn union_46_59() {
    union(46, 59)
}
#[test]
fn delta_46_60() {
    delta(46, 60)
}
#[test]
fn union_46_60() {
    union(46, 60)
}
#[test]
fn delta_46_61() {
    delta(46, 61)
}
#[test]
fn union_46_61() {
    union(46, 61)
}
#[test]
fn delta_46_62() {
    delta(46, 62)
}
#[test]
fn union_46_62() {
    union(46, 62)
}
#[test]
fn delta_46_63() {
    delta(46, 63)
}
#[test]
fn union_46_63() {
    union(46, 63)
}
#[test]
fn delta_47_00() {
    delta(47, 0)
}
#[test]
fn union_47_00() {
    union(47, 0)
}
#[test]
fn delta_47_01() {
    delta(47, 1)
}
#[test]
fn union_47_01() {
    union(47, 1)
}
#[test]
fn delta_47_02() {
    delta(47, 2)
}
#[test]
fn union_47_02() {
    union(47, 2)
}
#[test]
fn delta_47_03() {
    delta(47, 3)
}
#[test]
fn union_47_03() {
    union(47, 3)
}
#[test]
fn delta_47_04() {
    delta(47, 4)
}
#[test]
fn union_47_04() {
    union(47, 4)
}
#[test]
fn delta_47_05() {
    delta(47, 5)
}
#[test]
fn union_47_05() {
    union(47, 5)
}
#[test]
fn delta_47_06() {
    delta(47, 6)
}
#[test]
fn union_47_06() {
    union(47, 6)
}
#[test]
fn delta_47_07() {
    delta(47, 7)
}
#[test]
fn union_47_07() {
    union(47, 7)
}
#[test]
fn delta_47_08() {
    delta(47, 8)
}
#[test]
fn union_47_08() {
    union(47, 8)
}
#[test]
fn delta_47_09() {
    delta(47, 9)
}
#[test]
fn union_47_09() {
    union(47, 9)
}
#[test]
fn delta_47_10() {
    delta(47, 10)
}
#[test]
fn union_47_10() {
    union(47, 10)
}
#[test]
fn delta_47_11() {
    delta(47, 11)
}
#[test]
fn union_47_11() {
    union(47, 11)
}
#[test]
fn delta_47_12() {
    delta(47, 12)
}
#[test]
fn union_47_12() {
    union(47, 12)
}
#[test]
fn delta_47_13() {
    delta(47, 13)
}
#[test]
fn union_47_13() {
    union(47, 13)
}
#[test]
fn delta_47_14() {
    delta(47, 14)
}
#[test]
fn union_47_14() {
    union(47, 14)
}
#[test]
fn delta_47_15() {
    delta(47, 15)
}
#[test]
fn union_47_15() {
    union(47, 15)
}
#[test]
fn delta_47_16() {
    delta(47, 16)
}
#[test]
fn union_47_16() {
    union(47, 16)
}
#[test]
fn delta_47_17() {
    delta(47, 17)
}
#[test]
fn union_47_17() {
    union(47, 17)
}
#[test]
fn delta_47_18() {
    delta(47, 18)
}
#[test]
fn union_47_18() {
    union(47, 18)
}
#[test]
fn delta_47_19() {
    delta(47, 19)
}
#[test]
fn union_47_19() {
    union(47, 19)
}
#[test]
fn delta_47_20() {
    delta(47, 20)
}
#[test]
fn union_47_20() {
    union(47, 20)
}
#[test]
fn delta_47_21() {
    delta(47, 21)
}
#[test]
fn union_47_21() {
    union(47, 21)
}
#[test]
fn delta_47_22() {
    delta(47, 22)
}
#[test]
fn union_47_22() {
    union(47, 22)
}
#[test]
fn delta_47_23() {
    delta(47, 23)
}
#[test]
fn union_47_23() {
    union(47, 23)
}
#[test]
fn delta_47_24() {
    delta(47, 24)
}
#[test]
fn union_47_24() {
    union(47, 24)
}
#[test]
fn delta_47_25() {
    delta(47, 25)
}
#[test]
fn union_47_25() {
    union(47, 25)
}
#[test]
fn delta_47_26() {
    delta(47, 26)
}
#[test]
fn union_47_26() {
    union(47, 26)
}
#[test]
fn delta_47_27() {
    delta(47, 27)
}
#[test]
fn union_47_27() {
    union(47, 27)
}
#[test]
fn delta_47_28() {
    delta(47, 28)
}
#[test]
fn union_47_28() {
    union(47, 28)
}
#[test]
fn delta_47_29() {
    delta(47, 29)
}
#[test]
fn union_47_29() {
    union(47, 29)
}
#[test]
fn delta_47_30() {
    delta(47, 30)
}
#[test]
fn union_47_30() {
    union(47, 30)
}
#[test]
fn delta_47_31() {
    delta(47, 31)
}
#[test]
fn union_47_31() {
    union(47, 31)
}
#[test]
fn delta_47_32() {
    delta(47, 32)
}
#[test]
fn union_47_32() {
    union(47, 32)
}
#[test]
fn delta_47_33() {
    delta(47, 33)
}
#[test]
fn union_47_33() {
    union(47, 33)
}
#[test]
fn delta_47_34() {
    delta(47, 34)
}
#[test]
fn union_47_34() {
    union(47, 34)
}
#[test]
fn delta_47_35() {
    delta(47, 35)
}
#[test]
fn union_47_35() {
    union(47, 35)
}
#[test]
fn delta_47_36() {
    delta(47, 36)
}
#[test]
fn union_47_36() {
    union(47, 36)
}
#[test]
fn delta_47_37() {
    delta(47, 37)
}
#[test]
fn union_47_37() {
    union(47, 37)
}
#[test]
fn delta_47_38() {
    delta(47, 38)
}
#[test]
fn union_47_38() {
    union(47, 38)
}
#[test]
fn delta_47_39() {
    delta(47, 39)
}
#[test]
fn union_47_39() {
    union(47, 39)
}
#[test]
fn delta_47_40() {
    delta(47, 40)
}
#[test]
fn union_47_40() {
    union(47, 40)
}
#[test]
fn delta_47_41() {
    delta(47, 41)
}
#[test]
fn union_47_41() {
    union(47, 41)
}
#[test]
fn delta_47_42() {
    delta(47, 42)
}
#[test]
fn union_47_42() {
    union(47, 42)
}
#[test]
fn delta_47_43() {
    delta(47, 43)
}
#[test]
fn union_47_43() {
    union(47, 43)
}
#[test]
fn delta_47_44() {
    delta(47, 44)
}
#[test]
fn union_47_44() {
    union(47, 44)
}
#[test]
fn delta_47_45() {
    delta(47, 45)
}
#[test]
fn union_47_45() {
    union(47, 45)
}
#[test]
fn delta_47_46() {
    delta(47, 46)
}
#[test]
fn union_47_46() {
    union(47, 46)
}
#[test]
fn delta_47_47() {
    delta(47, 47)
}
#[test]
fn union_47_47() {
    union(47, 47)
}
#[test]
fn delta_47_48() {
    delta(47, 48)
}
#[test]
fn union_47_48() {
    union(47, 48)
}
#[test]
fn delta_47_49() {
    delta(47, 49)
}
#[test]
fn union_47_49() {
    union(47, 49)
}
#[test]
fn delta_47_50() {
    delta(47, 50)
}
#[test]
fn union_47_50() {
    union(47, 50)
}
#[test]
fn delta_47_51() {
    delta(47, 51)
}
#[test]
fn union_47_51() {
    union(47, 51)
}
#[test]
fn delta_47_52() {
    delta(47, 52)
}
#[test]
fn union_47_52() {
    union(47, 52)
}
#[test]
fn delta_47_53() {
    delta(47, 53)
}
#[test]
fn union_47_53() {
    union(47, 53)
}
#[test]
fn delta_47_54() {
    delta(47, 54)
}
#[test]
fn union_47_54() {
    union(47, 54)
}
#[test]
fn delta_47_55() {
    delta(47, 55)
}
#[test]
fn union_47_55() {
    union(47, 55)
}
#[test]
fn delta_47_56() {
    delta(47, 56)
}
#[test]
fn union_47_56() {
    union(47, 56)
}
#[test]
fn delta_47_57() {
    delta(47, 57)
}
#[test]
fn union_47_57() {
    union(47, 57)
}
#[test]
fn delta_47_58() {
    delta(47, 58)
}
#[test]
fn union_47_58() {
    union(47, 58)
}
#[test]
fn delta_47_59() {
    delta(47, 59)
}
#[test]
fn union_47_59() {
    union(47, 59)
}
#[test]
fn delta_47_60() {
    delta(47, 60)
}
#[test]
fn union_47_60() {
    union(47, 60)
}
#[test]
fn delta_47_61() {
    delta(47, 61)
}
#[test]
fn union_47_61() {
    union(47, 61)
}
#[test]
fn delta_47_62() {
    delta(47, 62)
}
#[test]
fn union_47_62() {
    union(47, 62)
}
#[test]
fn delta_47_63() {
    delta(47, 63)
}
#[test]
fn union_47_63() {
    union(47, 63)
}
#[test]
fn delta_48_00() {
    delta(48, 0)
}
#[test]
fn union_48_00() {
    union(48, 0)
}
#[test]
fn delta_48_01() {
    delta(48, 1)
}
#[test]
fn union_48_01() {
    union(48, 1)
}
#[test]
fn delta_48_02() {
    delta(48, 2)
}
#[test]
fn union_48_02() {
    union(48, 2)
}
#[test]
fn delta_48_03() {
    delta(48, 3)
}
#[test]
fn union_48_03() {
    union(48, 3)
}
#[test]
fn delta_48_04() {
    delta(48, 4)
}
#[test]
fn union_48_04() {
    union(48, 4)
}
#[test]
fn delta_48_05() {
    delta(48, 5)
}
#[test]
fn union_48_05() {
    union(48, 5)
}
#[test]
fn delta_48_06() {
    delta(48, 6)
}
#[test]
fn union_48_06() {
    union(48, 6)
}
#[test]
fn delta_48_07() {
    delta(48, 7)
}
#[test]
fn union_48_07() {
    union(48, 7)
}
#[test]
fn delta_48_08() {
    delta(48, 8)
}
#[test]
fn union_48_08() {
    union(48, 8)
}
#[test]
fn delta_48_09() {
    delta(48, 9)
}
#[test]
fn union_48_09() {
    union(48, 9)
}
#[test]
fn delta_48_10() {
    delta(48, 10)
}
#[test]
fn union_48_10() {
    union(48, 10)
}
#[test]
fn delta_48_11() {
    delta(48, 11)
}
#[test]
fn union_48_11() {
    union(48, 11)
}
#[test]
fn delta_48_12() {
    delta(48, 12)
}
#[test]
fn union_48_12() {
    union(48, 12)
}
#[test]
fn delta_48_13() {
    delta(48, 13)
}
#[test]
fn union_48_13() {
    union(48, 13)
}
#[test]
fn delta_48_14() {
    delta(48, 14)
}
#[test]
fn union_48_14() {
    union(48, 14)
}
#[test]
fn delta_48_15() {
    delta(48, 15)
}
#[test]
fn union_48_15() {
    union(48, 15)
}
#[test]
fn delta_48_16() {
    delta(48, 16)
}
#[test]
fn union_48_16() {
    union(48, 16)
}
#[test]
fn delta_48_17() {
    delta(48, 17)
}
#[test]
fn union_48_17() {
    union(48, 17)
}
#[test]
fn delta_48_18() {
    delta(48, 18)
}
#[test]
fn union_48_18() {
    union(48, 18)
}
#[test]
fn delta_48_19() {
    delta(48, 19)
}
#[test]
fn union_48_19() {
    union(48, 19)
}
#[test]
fn delta_48_20() {
    delta(48, 20)
}
#[test]
fn union_48_20() {
    union(48, 20)
}
#[test]
fn delta_48_21() {
    delta(48, 21)
}
#[test]
fn union_48_21() {
    union(48, 21)
}
#[test]
fn delta_48_22() {
    delta(48, 22)
}
#[test]
fn union_48_22() {
    union(48, 22)
}
#[test]
fn delta_48_23() {
    delta(48, 23)
}
#[test]
fn union_48_23() {
    union(48, 23)
}
#[test]
fn delta_48_24() {
    delta(48, 24)
}
#[test]
fn union_48_24() {
    union(48, 24)
}
#[test]
fn delta_48_25() {
    delta(48, 25)
}
#[test]
fn union_48_25() {
    union(48, 25)
}
#[test]
fn delta_48_26() {
    delta(48, 26)
}
#[test]
fn union_48_26() {
    union(48, 26)
}
#[test]
fn delta_48_27() {
    delta(48, 27)
}
#[test]
fn union_48_27() {
    union(48, 27)
}
#[test]
fn delta_48_28() {
    delta(48, 28)
}
#[test]
fn union_48_28() {
    union(48, 28)
}
#[test]
fn delta_48_29() {
    delta(48, 29)
}
#[test]
fn union_48_29() {
    union(48, 29)
}
#[test]
fn delta_48_30() {
    delta(48, 30)
}
#[test]
fn union_48_30() {
    union(48, 30)
}
#[test]
fn delta_48_31() {
    delta(48, 31)
}
#[test]
fn union_48_31() {
    union(48, 31)
}
#[test]
fn delta_48_32() {
    delta(48, 32)
}
#[test]
fn union_48_32() {
    union(48, 32)
}
#[test]
fn delta_48_33() {
    delta(48, 33)
}
#[test]
fn union_48_33() {
    union(48, 33)
}
#[test]
fn delta_48_34() {
    delta(48, 34)
}
#[test]
fn union_48_34() {
    union(48, 34)
}
#[test]
fn delta_48_35() {
    delta(48, 35)
}
#[test]
fn union_48_35() {
    union(48, 35)
}
#[test]
fn delta_48_36() {
    delta(48, 36)
}
#[test]
fn union_48_36() {
    union(48, 36)
}
#[test]
fn delta_48_37() {
    delta(48, 37)
}
#[test]
fn union_48_37() {
    union(48, 37)
}
#[test]
fn delta_48_38() {
    delta(48, 38)
}
#[test]
fn union_48_38() {
    union(48, 38)
}
#[test]
fn delta_48_39() {
    delta(48, 39)
}
#[test]
fn union_48_39() {
    union(48, 39)
}
#[test]
fn delta_48_40() {
    delta(48, 40)
}
#[test]
fn union_48_40() {
    union(48, 40)
}
#[test]
fn delta_48_41() {
    delta(48, 41)
}
#[test]
fn union_48_41() {
    union(48, 41)
}
#[test]
fn delta_48_42() {
    delta(48, 42)
}
#[test]
fn union_48_42() {
    union(48, 42)
}
#[test]
fn delta_48_43() {
    delta(48, 43)
}
#[test]
fn union_48_43() {
    union(48, 43)
}
#[test]
fn delta_48_44() {
    delta(48, 44)
}
#[test]
fn union_48_44() {
    union(48, 44)
}
#[test]
fn delta_48_45() {
    delta(48, 45)
}
#[test]
fn union_48_45() {
    union(48, 45)
}
#[test]
fn delta_48_46() {
    delta(48, 46)
}
#[test]
fn union_48_46() {
    union(48, 46)
}
#[test]
fn delta_48_47() {
    delta(48, 47)
}
#[test]
fn union_48_47() {
    union(48, 47)
}
#[test]
fn delta_48_48() {
    delta(48, 48)
}
#[test]
fn union_48_48() {
    union(48, 48)
}
#[test]
fn delta_48_49() {
    delta(48, 49)
}
#[test]
fn union_48_49() {
    union(48, 49)
}
#[test]
fn delta_48_50() {
    delta(48, 50)
}
#[test]
fn union_48_50() {
    union(48, 50)
}
#[test]
fn delta_48_51() {
    delta(48, 51)
}
#[test]
fn union_48_51() {
    union(48, 51)
}
#[test]
fn delta_48_52() {
    delta(48, 52)
}
#[test]
fn union_48_52() {
    union(48, 52)
}
#[test]
fn delta_48_53() {
    delta(48, 53)
}
#[test]
fn union_48_53() {
    union(48, 53)
}
#[test]
fn delta_48_54() {
    delta(48, 54)
}
#[test]
fn union_48_54() {
    union(48, 54)
}
#[test]
fn delta_48_55() {
    delta(48, 55)
}
#[test]
fn union_48_55() {
    union(48, 55)
}
#[test]
fn delta_48_56() {
    delta(48, 56)
}
#[test]
fn union_48_56() {
    union(48, 56)
}
#[test]
fn delta_48_57() {
    delta(48, 57)
}
#[test]
fn union_48_57() {
    union(48, 57)
}
#[test]
fn delta_48_58() {
    delta(48, 58)
}
#[test]
fn union_48_58() {
    union(48, 58)
}
#[test]
fn delta_48_59() {
    delta(48, 59)
}
#[test]
fn union_48_59() {
    union(48, 59)
}
#[test]
fn delta_48_60() {
    delta(48, 60)
}
#[test]
fn union_48_60() {
    union(48, 60)
}
#[test]
fn delta_48_61() {
    delta(48, 61)
}
#[test]
fn union_48_61() {
    union(48, 61)
}
#[test]
fn delta_48_62() {
    delta(48, 62)
}
#[test]
fn union_48_62() {
    union(48, 62)
}
#[test]
fn delta_48_63() {
    delta(48, 63)
}
#[test]
fn union_48_63() {
    union(48, 63)
}
#[test]
fn delta_49_00() {
    delta(49, 0)
}
#[test]
fn union_49_00() {
    union(49, 0)
}
#[test]
fn delta_49_01() {
    delta(49, 1)
}
#[test]
fn union_49_01() {
    union(49, 1)
}
#[test]
fn delta_49_02() {
    delta(49, 2)
}
#[test]
fn union_49_02() {
    union(49, 2)
}
#[test]
fn delta_49_03() {
    delta(49, 3)
}
#[test]
fn union_49_03() {
    union(49, 3)
}
#[test]
fn delta_49_04() {
    delta(49, 4)
}
#[test]
fn union_49_04() {
    union(49, 4)
}
#[test]
fn delta_49_05() {
    delta(49, 5)
}
#[test]
fn union_49_05() {
    union(49, 5)
}
#[test]
fn delta_49_06() {
    delta(49, 6)
}
#[test]
fn union_49_06() {
    union(49, 6)
}
#[test]
fn delta_49_07() {
    delta(49, 7)
}
#[test]
fn union_49_07() {
    union(49, 7)
}
#[test]
fn delta_49_08() {
    delta(49, 8)
}
#[test]
fn union_49_08() {
    union(49, 8)
}
#[test]
fn delta_49_09() {
    delta(49, 9)
}
#[test]
fn union_49_09() {
    union(49, 9)
}
#[test]
fn delta_49_10() {
    delta(49, 10)
}
#[test]
fn union_49_10() {
    union(49, 10)
}
#[test]
fn delta_49_11() {
    delta(49, 11)
}
#[test]
fn union_49_11() {
    union(49, 11)
}
#[test]
fn delta_49_12() {
    delta(49, 12)
}
#[test]
fn union_49_12() {
    union(49, 12)
}
#[test]
fn delta_49_13() {
    delta(49, 13)
}
#[test]
fn union_49_13() {
    union(49, 13)
}
#[test]
fn delta_49_14() {
    delta(49, 14)
}
#[test]
fn union_49_14() {
    union(49, 14)
}
#[test]
fn delta_49_15() {
    delta(49, 15)
}
#[test]
fn union_49_15() {
    union(49, 15)
}
#[test]
fn delta_49_16() {
    delta(49, 16)
}
#[test]
fn union_49_16() {
    union(49, 16)
}
#[test]
fn delta_49_17() {
    delta(49, 17)
}
#[test]
fn union_49_17() {
    union(49, 17)
}
#[test]
fn delta_49_18() {
    delta(49, 18)
}
#[test]
fn union_49_18() {
    union(49, 18)
}
#[test]
fn delta_49_19() {
    delta(49, 19)
}
#[test]
fn union_49_19() {
    union(49, 19)
}
#[test]
fn delta_49_20() {
    delta(49, 20)
}
#[test]
fn union_49_20() {
    union(49, 20)
}
#[test]
fn delta_49_21() {
    delta(49, 21)
}
#[test]
fn union_49_21() {
    union(49, 21)
}
#[test]
fn delta_49_22() {
    delta(49, 22)
}
#[test]
fn union_49_22() {
    union(49, 22)
}
#[test]
fn delta_49_23() {
    delta(49, 23)
}
#[test]
fn union_49_23() {
    union(49, 23)
}
#[test]
fn delta_49_24() {
    delta(49, 24)
}
#[test]
fn union_49_24() {
    union(49, 24)
}
#[test]
fn delta_49_25() {
    delta(49, 25)
}
#[test]
fn union_49_25() {
    union(49, 25)
}
#[test]
fn delta_49_26() {
    delta(49, 26)
}
#[test]
fn union_49_26() {
    union(49, 26)
}
#[test]
fn delta_49_27() {
    delta(49, 27)
}
#[test]
fn union_49_27() {
    union(49, 27)
}
#[test]
fn delta_49_28() {
    delta(49, 28)
}
#[test]
fn union_49_28() {
    union(49, 28)
}
#[test]
fn delta_49_29() {
    delta(49, 29)
}
#[test]
fn union_49_29() {
    union(49, 29)
}
#[test]
fn delta_49_30() {
    delta(49, 30)
}
#[test]
fn union_49_30() {
    union(49, 30)
}
#[test]
fn delta_49_31() {
    delta(49, 31)
}
#[test]
fn union_49_31() {
    union(49, 31)
}
#[test]
fn delta_49_32() {
    delta(49, 32)
}
#[test]
fn union_49_32() {
    union(49, 32)
}
#[test]
fn delta_49_33() {
    delta(49, 33)
}
#[test]
fn union_49_33() {
    union(49, 33)
}
#[test]
fn delta_49_34() {
    delta(49, 34)
}
#[test]
fn union_49_34() {
    union(49, 34)
}
#[test]
fn delta_49_35() {
    delta(49, 35)
}
#[test]
fn union_49_35() {
    union(49, 35)
}
#[test]
fn delta_49_36() {
    delta(49, 36)
}
#[test]
fn union_49_36() {
    union(49, 36)
}
#[test]
fn delta_49_37() {
    delta(49, 37)
}
#[test]
fn union_49_37() {
    union(49, 37)
}
#[test]
fn delta_49_38() {
    delta(49, 38)
}
#[test]
fn union_49_38() {
    union(49, 38)
}
#[test]
fn delta_49_39() {
    delta(49, 39)
}
#[test]
fn union_49_39() {
    union(49, 39)
}
#[test]
fn delta_49_40() {
    delta(49, 40)
}
#[test]
fn union_49_40() {
    union(49, 40)
}
#[test]
fn delta_49_41() {
    delta(49, 41)
}
#[test]
fn union_49_41() {
    union(49, 41)
}
#[test]
fn delta_49_42() {
    delta(49, 42)
}
#[test]
fn union_49_42() {
    union(49, 42)
}
#[test]
fn delta_49_43() {
    delta(49, 43)
}
#[test]
fn union_49_43() {
    union(49, 43)
}
#[test]
fn delta_49_44() {
    delta(49, 44)
}
#[test]
fn union_49_44() {
    union(49, 44)
}
#[test]
fn delta_49_45() {
    delta(49, 45)
}
#[test]
fn union_49_45() {
    union(49, 45)
}
#[test]
fn delta_49_46() {
    delta(49, 46)
}
#[test]
fn union_49_46() {
    union(49, 46)
}
#[test]
fn delta_49_47() {
    delta(49, 47)
}
#[test]
fn union_49_47() {
    union(49, 47)
}
#[test]
fn delta_49_48() {
    delta(49, 48)
}
#[test]
fn union_49_48() {
    union(49, 48)
}
#[test]
fn delta_49_49() {
    delta(49, 49)
}
#[test]
fn union_49_49() {
    union(49, 49)
}
#[test]
fn delta_49_50() {
    delta(49, 50)
}
#[test]
fn union_49_50() {
    union(49, 50)
}
#[test]
fn delta_49_51() {
    delta(49, 51)
}
#[test]
fn union_49_51() {
    union(49, 51)
}
#[test]
fn delta_49_52() {
    delta(49, 52)
}
#[test]
fn union_49_52() {
    union(49, 52)
}
#[test]
fn delta_49_53() {
    delta(49, 53)
}
#[test]
fn union_49_53() {
    union(49, 53)
}
#[test]
fn delta_49_54() {
    delta(49, 54)
}
#[test]
fn union_49_54() {
    union(49, 54)
}
#[test]
fn delta_49_55() {
    delta(49, 55)
}
#[test]
fn union_49_55() {
    union(49, 55)
}
#[test]
fn delta_49_56() {
    delta(49, 56)
}
#[test]
fn union_49_56() {
    union(49, 56)
}
#[test]
fn delta_49_57() {
    delta(49, 57)
}
#[test]
fn union_49_57() {
    union(49, 57)
}
#[test]
fn delta_49_58() {
    delta(49, 58)
}
#[test]
fn union_49_58() {
    union(49, 58)
}
#[test]
fn delta_49_59() {
    delta(49, 59)
}
#[test]
fn union_49_59() {
    union(49, 59)
}
#[test]
fn delta_49_60() {
    delta(49, 60)
}
#[test]
fn union_49_60() {
    union(49, 60)
}
#[test]
fn delta_49_61() {
    delta(49, 61)
}
#[test]
fn union_49_61() {
    union(49, 61)
}
#[test]
fn delta_49_62() {
    delta(49, 62)
}
#[test]
fn union_49_62() {
    union(49, 62)
}
#[test]
fn delta_49_63() {
    delta(49, 63)
}
#[test]
fn union_49_63() {
    union(49, 63)
}
#[test]
fn delta_50_00() {
    delta(50, 0)
}
#[test]
fn union_50_00() {
    union(50, 0)
}
#[test]
fn delta_50_01() {
    delta(50, 1)
}
#[test]
fn union_50_01() {
    union(50, 1)
}
#[test]
fn delta_50_02() {
    delta(50, 2)
}
#[test]
fn union_50_02() {
    union(50, 2)
}
#[test]
fn delta_50_03() {
    delta(50, 3)
}
#[test]
fn union_50_03() {
    union(50, 3)
}
#[test]
fn delta_50_04() {
    delta(50, 4)
}
#[test]
fn union_50_04() {
    union(50, 4)
}
#[test]
fn delta_50_05() {
    delta(50, 5)
}
#[test]
fn union_50_05() {
    union(50, 5)
}
#[test]
fn delta_50_06() {
    delta(50, 6)
}
#[test]
fn union_50_06() {
    union(50, 6)
}
#[test]
fn delta_50_07() {
    delta(50, 7)
}
#[test]
fn union_50_07() {
    union(50, 7)
}
#[test]
fn delta_50_08() {
    delta(50, 8)
}
#[test]
fn union_50_08() {
    union(50, 8)
}
#[test]
fn delta_50_09() {
    delta(50, 9)
}
#[test]
fn union_50_09() {
    union(50, 9)
}
#[test]
fn delta_50_10() {
    delta(50, 10)
}
#[test]
fn union_50_10() {
    union(50, 10)
}
#[test]
fn delta_50_11() {
    delta(50, 11)
}
#[test]
fn union_50_11() {
    union(50, 11)
}
#[test]
fn delta_50_12() {
    delta(50, 12)
}
#[test]
fn union_50_12() {
    union(50, 12)
}
#[test]
fn delta_50_13() {
    delta(50, 13)
}
#[test]
fn union_50_13() {
    union(50, 13)
}
#[test]
fn delta_50_14() {
    delta(50, 14)
}
#[test]
fn union_50_14() {
    union(50, 14)
}
#[test]
fn delta_50_15() {
    delta(50, 15)
}
#[test]
fn union_50_15() {
    union(50, 15)
}
#[test]
fn delta_50_16() {
    delta(50, 16)
}
#[test]
fn union_50_16() {
    union(50, 16)
}
#[test]
fn delta_50_17() {
    delta(50, 17)
}
#[test]
fn union_50_17() {
    union(50, 17)
}
#[test]
fn delta_50_18() {
    delta(50, 18)
}
#[test]
fn union_50_18() {
    union(50, 18)
}
#[test]
fn delta_50_19() {
    delta(50, 19)
}
#[test]
fn union_50_19() {
    union(50, 19)
}
#[test]
fn delta_50_20() {
    delta(50, 20)
}
#[test]
fn union_50_20() {
    union(50, 20)
}
#[test]
fn delta_50_21() {
    delta(50, 21)
}
#[test]
fn union_50_21() {
    union(50, 21)
}
#[test]
fn delta_50_22() {
    delta(50, 22)
}
#[test]
fn union_50_22() {
    union(50, 22)
}
#[test]
fn delta_50_23() {
    delta(50, 23)
}
#[test]
fn union_50_23() {
    union(50, 23)
}
#[test]
fn delta_50_24() {
    delta(50, 24)
}
#[test]
fn union_50_24() {
    union(50, 24)
}
#[test]
fn delta_50_25() {
    delta(50, 25)
}
#[test]
fn union_50_25() {
    union(50, 25)
}
#[test]
fn delta_50_26() {
    delta(50, 26)
}
#[test]
fn union_50_26() {
    union(50, 26)
}
#[test]
fn delta_50_27() {
    delta(50, 27)
}
#[test]
fn union_50_27() {
    union(50, 27)
}
#[test]
fn delta_50_28() {
    delta(50, 28)
}
#[test]
fn union_50_28() {
    union(50, 28)
}
#[test]
fn delta_50_29() {
    delta(50, 29)
}
#[test]
fn union_50_29() {
    union(50, 29)
}
#[test]
fn delta_50_30() {
    delta(50, 30)
}
#[test]
fn union_50_30() {
    union(50, 30)
}
#[test]
fn delta_50_31() {
    delta(50, 31)
}
#[test]
fn union_50_31() {
    union(50, 31)
}
#[test]
fn delta_50_32() {
    delta(50, 32)
}
#[test]
fn union_50_32() {
    union(50, 32)
}
#[test]
fn delta_50_33() {
    delta(50, 33)
}
#[test]
fn union_50_33() {
    union(50, 33)
}
#[test]
fn delta_50_34() {
    delta(50, 34)
}
#[test]
fn union_50_34() {
    union(50, 34)
}
#[test]
fn delta_50_35() {
    delta(50, 35)
}
#[test]
fn union_50_35() {
    union(50, 35)
}
#[test]
fn delta_50_36() {
    delta(50, 36)
}
#[test]
fn union_50_36() {
    union(50, 36)
}
#[test]
fn delta_50_37() {
    delta(50, 37)
}
#[test]
fn union_50_37() {
    union(50, 37)
}
#[test]
fn delta_50_38() {
    delta(50, 38)
}
#[test]
fn union_50_38() {
    union(50, 38)
}
#[test]
fn delta_50_39() {
    delta(50, 39)
}
#[test]
fn union_50_39() {
    union(50, 39)
}
#[test]
fn delta_50_40() {
    delta(50, 40)
}
#[test]
fn union_50_40() {
    union(50, 40)
}
#[test]
fn delta_50_41() {
    delta(50, 41)
}
#[test]
fn union_50_41() {
    union(50, 41)
}
#[test]
fn delta_50_42() {
    delta(50, 42)
}
#[test]
fn union_50_42() {
    union(50, 42)
}
#[test]
fn delta_50_43() {
    delta(50, 43)
}
#[test]
fn union_50_43() {
    union(50, 43)
}
#[test]
fn delta_50_44() {
    delta(50, 44)
}
#[test]
fn union_50_44() {
    union(50, 44)
}
#[test]
fn delta_50_45() {
    delta(50, 45)
}
#[test]
fn union_50_45() {
    union(50, 45)
}
#[test]
fn delta_50_46() {
    delta(50, 46)
}
#[test]
fn union_50_46() {
    union(50, 46)
}
#[test]
fn delta_50_47() {
    delta(50, 47)
}
#[test]
fn union_50_47() {
    union(50, 47)
}
#[test]
fn delta_50_48() {
    delta(50, 48)
}
#[test]
fn union_50_48() {
    union(50, 48)
}
#[test]
fn delta_50_49() {
    delta(50, 49)
}
#[test]
fn union_50_49() {
    union(50, 49)
}
#[test]
fn delta_50_50() {
    delta(50, 50)
}
#[test]
fn union_50_50() {
    union(50, 50)
}
#[test]
fn delta_50_51() {
    delta(50, 51)
}
#[test]
fn union_50_51() {
    union(50, 51)
}
#[test]
fn delta_50_52() {
    delta(50, 52)
}
#[test]
fn union_50_52() {
    union(50, 52)
}
#[test]
fn delta_50_53() {
    delta(50, 53)
}
#[test]
fn union_50_53() {
    union(50, 53)
}
#[test]
fn delta_50_54() {
    delta(50, 54)
}
#[test]
fn union_50_54() {
    union(50, 54)
}
#[test]
fn delta_50_55() {
    delta(50, 55)
}
#[test]
fn union_50_55() {
    union(50, 55)
}
#[test]
fn delta_50_56() {
    delta(50, 56)
}
#[test]
fn union_50_56() {
    union(50, 56)
}
#[test]
fn delta_50_57() {
    delta(50, 57)
}
#[test]
fn union_50_57() {
    union(50, 57)
}
#[test]
fn delta_50_58() {
    delta(50, 58)
}
#[test]
fn union_50_58() {
    union(50, 58)
}
#[test]
fn delta_50_59() {
    delta(50, 59)
}
#[test]
fn union_50_59() {
    union(50, 59)
}
#[test]
fn delta_50_60() {
    delta(50, 60)
}
#[test]
fn union_50_60() {
    union(50, 60)
}
#[test]
fn delta_50_61() {
    delta(50, 61)
}
#[test]
fn union_50_61() {
    union(50, 61)
}
#[test]
fn delta_50_62() {
    delta(50, 62)
}
#[test]
fn union_50_62() {
    union(50, 62)
}
#[test]
fn delta_50_63() {
    delta(50, 63)
}
#[test]
fn union_50_63() {
    union(50, 63)
}
#[test]
fn delta_51_00() {
    delta(51, 0)
}
#[test]
fn union_51_00() {
    union(51, 0)
}
#[test]
fn delta_51_01() {
    delta(51, 1)
}
#[test]
fn union_51_01() {
    union(51, 1)
}
#[test]
fn delta_51_02() {
    delta(51, 2)
}
#[test]
fn union_51_02() {
    union(51, 2)
}
#[test]
fn delta_51_03() {
    delta(51, 3)
}
#[test]
fn union_51_03() {
    union(51, 3)
}
#[test]
fn delta_51_04() {
    delta(51, 4)
}
#[test]
fn union_51_04() {
    union(51, 4)
}
#[test]
fn delta_51_05() {
    delta(51, 5)
}
#[test]
fn union_51_05() {
    union(51, 5)
}
#[test]
fn delta_51_06() {
    delta(51, 6)
}
#[test]
fn union_51_06() {
    union(51, 6)
}
#[test]
fn delta_51_07() {
    delta(51, 7)
}
#[test]
fn union_51_07() {
    union(51, 7)
}
#[test]
fn delta_51_08() {
    delta(51, 8)
}
#[test]
fn union_51_08() {
    union(51, 8)
}
#[test]
fn delta_51_09() {
    delta(51, 9)
}
#[test]
fn union_51_09() {
    union(51, 9)
}
#[test]
fn delta_51_10() {
    delta(51, 10)
}
#[test]
fn union_51_10() {
    union(51, 10)
}
#[test]
fn delta_51_11() {
    delta(51, 11)
}
#[test]
fn union_51_11() {
    union(51, 11)
}
#[test]
fn delta_51_12() {
    delta(51, 12)
}
#[test]
fn union_51_12() {
    union(51, 12)
}
#[test]
fn delta_51_13() {
    delta(51, 13)
}
#[test]
fn union_51_13() {
    union(51, 13)
}
#[test]
fn delta_51_14() {
    delta(51, 14)
}
#[test]
fn union_51_14() {
    union(51, 14)
}
#[test]
fn delta_51_15() {
    delta(51, 15)
}
#[test]
fn union_51_15() {
    union(51, 15)
}
#[test]
fn delta_51_16() {
    delta(51, 16)
}
#[test]
fn union_51_16() {
    union(51, 16)
}
#[test]
fn delta_51_17() {
    delta(51, 17)
}
#[test]
fn union_51_17() {
    union(51, 17)
}
#[test]
fn delta_51_18() {
    delta(51, 18)
}
#[test]
fn union_51_18() {
    union(51, 18)
}
#[test]
fn delta_51_19() {
    delta(51, 19)
}
#[test]
fn union_51_19() {
    union(51, 19)
}
#[test]
fn delta_51_20() {
    delta(51, 20)
}
#[test]
fn union_51_20() {
    union(51, 20)
}
#[test]
fn delta_51_21() {
    delta(51, 21)
}
#[test]
fn union_51_21() {
    union(51, 21)
}
#[test]
fn delta_51_22() {
    delta(51, 22)
}
#[test]
fn union_51_22() {
    union(51, 22)
}
#[test]
fn delta_51_23() {
    delta(51, 23)
}
#[test]
fn union_51_23() {
    union(51, 23)
}
#[test]
fn delta_51_24() {
    delta(51, 24)
}
#[test]
fn union_51_24() {
    union(51, 24)
}
#[test]
fn delta_51_25() {
    delta(51, 25)
}
#[test]
fn union_51_25() {
    union(51, 25)
}
#[test]
fn delta_51_26() {
    delta(51, 26)
}
#[test]
fn union_51_26() {
    union(51, 26)
}
#[test]
fn delta_51_27() {
    delta(51, 27)
}
#[test]
fn union_51_27() {
    union(51, 27)
}
#[test]
fn delta_51_28() {
    delta(51, 28)
}
#[test]
fn union_51_28() {
    union(51, 28)
}
#[test]
fn delta_51_29() {
    delta(51, 29)
}
#[test]
fn union_51_29() {
    union(51, 29)
}
#[test]
fn delta_51_30() {
    delta(51, 30)
}
#[test]
fn union_51_30() {
    union(51, 30)
}
#[test]
fn delta_51_31() {
    delta(51, 31)
}
#[test]
fn union_51_31() {
    union(51, 31)
}
#[test]
fn delta_51_32() {
    delta(51, 32)
}
#[test]
fn union_51_32() {
    union(51, 32)
}
#[test]
fn delta_51_33() {
    delta(51, 33)
}
#[test]
fn union_51_33() {
    union(51, 33)
}
#[test]
fn delta_51_34() {
    delta(51, 34)
}
#[test]
fn union_51_34() {
    union(51, 34)
}
#[test]
fn delta_51_35() {
    delta(51, 35)
}
#[test]
fn union_51_35() {
    union(51, 35)
}
#[test]
fn delta_51_36() {
    delta(51, 36)
}
#[test]
fn union_51_36() {
    union(51, 36)
}
#[test]
fn delta_51_37() {
    delta(51, 37)
}
#[test]
fn union_51_37() {
    union(51, 37)
}
#[test]
fn delta_51_38() {
    delta(51, 38)
}
#[test]
fn union_51_38() {
    union(51, 38)
}
#[test]
fn delta_51_39() {
    delta(51, 39)
}
#[test]
fn union_51_39() {
    union(51, 39)
}
#[test]
fn delta_51_40() {
    delta(51, 40)
}
#[test]
fn union_51_40() {
    union(51, 40)
}
#[test]
fn delta_51_41() {
    delta(51, 41)
}
#[test]
fn union_51_41() {
    union(51, 41)
}
#[test]
fn delta_51_42() {
    delta(51, 42)
}
#[test]
fn union_51_42() {
    union(51, 42)
}
#[test]
fn delta_51_43() {
    delta(51, 43)
}
#[test]
fn union_51_43() {
    union(51, 43)
}
#[test]
fn delta_51_44() {
    delta(51, 44)
}
#[test]
fn union_51_44() {
    union(51, 44)
}
#[test]
fn delta_51_45() {
    delta(51, 45)
}
#[test]
fn union_51_45() {
    union(51, 45)
}
#[test]
fn delta_51_46() {
    delta(51, 46)
}
#[test]
fn union_51_46() {
    union(51, 46)
}
#[test]
fn delta_51_47() {
    delta(51, 47)
}
#[test]
fn union_51_47() {
    union(51, 47)
}
#[test]
fn delta_51_48() {
    delta(51, 48)
}
#[test]
fn union_51_48() {
    union(51, 48)
}
#[test]
fn delta_51_49() {
    delta(51, 49)
}
#[test]
fn union_51_49() {
    union(51, 49)
}
#[test]
fn delta_51_50() {
    delta(51, 50)
}
#[test]
fn union_51_50() {
    union(51, 50)
}
#[test]
fn delta_51_51() {
    delta(51, 51)
}
#[test]
fn union_51_51() {
    union(51, 51)
}
#[test]
fn delta_51_52() {
    delta(51, 52)
}
#[test]
fn union_51_52() {
    union(51, 52)
}
#[test]
fn delta_51_53() {
    delta(51, 53)
}
#[test]
fn union_51_53() {
    union(51, 53)
}
#[test]
fn delta_51_54() {
    delta(51, 54)
}
#[test]
fn union_51_54() {
    union(51, 54)
}
#[test]
fn delta_51_55() {
    delta(51, 55)
}
#[test]
fn union_51_55() {
    union(51, 55)
}
#[test]
fn delta_51_56() {
    delta(51, 56)
}
#[test]
fn union_51_56() {
    union(51, 56)
}
#[test]
fn delta_51_57() {
    delta(51, 57)
}
#[test]
fn union_51_57() {
    union(51, 57)
}
#[test]
fn delta_51_58() {
    delta(51, 58)
}
#[test]
fn union_51_58() {
    union(51, 58)
}
#[test]
fn delta_51_59() {
    delta(51, 59)
}
#[test]
fn union_51_59() {
    union(51, 59)
}
#[test]
fn delta_51_60() {
    delta(51, 60)
}
#[test]
fn union_51_60() {
    union(51, 60)
}
#[test]
fn delta_51_61() {
    delta(51, 61)
}
#[test]
fn union_51_61() {
    union(51, 61)
}
#[test]
fn delta_51_62() {
    delta(51, 62)
}
#[test]
fn union_51_62() {
    union(51, 62)
}
#[test]
fn delta_51_63() {
    delta(51, 63)
}
#[test]
fn union_51_63() {
    union(51, 63)
}
#[test]
fn delta_52_00() {
    delta(52, 0)
}
#[test]
fn union_52_00() {
    union(52, 0)
}
#[test]
fn delta_52_01() {
    delta(52, 1)
}
#[test]
fn union_52_01() {
    union(52, 1)
}
#[test]
fn delta_52_02() {
    delta(52, 2)
}
#[test]
fn union_52_02() {
    union(52, 2)
}
#[test]
fn delta_52_03() {
    delta(52, 3)
}
#[test]
fn union_52_03() {
    union(52, 3)
}
#[test]
fn delta_52_04() {
    delta(52, 4)
}
#[test]
fn union_52_04() {
    union(52, 4)
}
#[test]
fn delta_52_05() {
    delta(52, 5)
}
#[test]
fn union_52_05() {
    union(52, 5)
}
#[test]
fn delta_52_06() {
    delta(52, 6)
}
#[test]
fn union_52_06() {
    union(52, 6)
}
#[test]
fn delta_52_07() {
    delta(52, 7)
}
#[test]
fn union_52_07() {
    union(52, 7)
}
#[test]
fn delta_52_08() {
    delta(52, 8)
}
#[test]
fn union_52_08() {
    union(52, 8)
}
#[test]
fn delta_52_09() {
    delta(52, 9)
}
#[test]
fn union_52_09() {
    union(52, 9)
}
#[test]
fn delta_52_10() {
    delta(52, 10)
}
#[test]
fn union_52_10() {
    union(52, 10)
}
#[test]
fn delta_52_11() {
    delta(52, 11)
}
#[test]
fn union_52_11() {
    union(52, 11)
}
#[test]
fn delta_52_12() {
    delta(52, 12)
}
#[test]
fn union_52_12() {
    union(52, 12)
}
#[test]
fn delta_52_13() {
    delta(52, 13)
}
#[test]
fn union_52_13() {
    union(52, 13)
}
#[test]
fn delta_52_14() {
    delta(52, 14)
}
#[test]
fn union_52_14() {
    union(52, 14)
}
#[test]
fn delta_52_15() {
    delta(52, 15)
}
#[test]
fn union_52_15() {
    union(52, 15)
}
#[test]
fn delta_52_16() {
    delta(52, 16)
}
#[test]
fn union_52_16() {
    union(52, 16)
}
#[test]
fn delta_52_17() {
    delta(52, 17)
}
#[test]
fn union_52_17() {
    union(52, 17)
}
#[test]
fn delta_52_18() {
    delta(52, 18)
}
#[test]
fn union_52_18() {
    union(52, 18)
}
#[test]
fn delta_52_19() {
    delta(52, 19)
}
#[test]
fn union_52_19() {
    union(52, 19)
}
#[test]
fn delta_52_20() {
    delta(52, 20)
}
#[test]
fn union_52_20() {
    union(52, 20)
}
#[test]
fn delta_52_21() {
    delta(52, 21)
}
#[test]
fn union_52_21() {
    union(52, 21)
}
#[test]
fn delta_52_22() {
    delta(52, 22)
}
#[test]
fn union_52_22() {
    union(52, 22)
}
#[test]
fn delta_52_23() {
    delta(52, 23)
}
#[test]
fn union_52_23() {
    union(52, 23)
}
#[test]
fn delta_52_24() {
    delta(52, 24)
}
#[test]
fn union_52_24() {
    union(52, 24)
}
#[test]
fn delta_52_25() {
    delta(52, 25)
}
#[test]
fn union_52_25() {
    union(52, 25)
}
#[test]
fn delta_52_26() {
    delta(52, 26)
}
#[test]
fn union_52_26() {
    union(52, 26)
}
#[test]
fn delta_52_27() {
    delta(52, 27)
}
#[test]
fn union_52_27() {
    union(52, 27)
}
#[test]
fn delta_52_28() {
    delta(52, 28)
}
#[test]
fn union_52_28() {
    union(52, 28)
}
#[test]
fn delta_52_29() {
    delta(52, 29)
}
#[test]
fn union_52_29() {
    union(52, 29)
}
#[test]
fn delta_52_30() {
    delta(52, 30)
}
#[test]
fn union_52_30() {
    union(52, 30)
}
#[test]
fn delta_52_31() {
    delta(52, 31)
}
#[test]
fn union_52_31() {
    union(52, 31)
}
#[test]
fn delta_52_32() {
    delta(52, 32)
}
#[test]
fn union_52_32() {
    union(52, 32)
}
#[test]
fn delta_52_33() {
    delta(52, 33)
}
#[test]
fn union_52_33() {
    union(52, 33)
}
#[test]
fn delta_52_34() {
    delta(52, 34)
}
#[test]
fn union_52_34() {
    union(52, 34)
}
#[test]
fn delta_52_35() {
    delta(52, 35)
}
#[test]
fn union_52_35() {
    union(52, 35)
}
#[test]
fn delta_52_36() {
    delta(52, 36)
}
#[test]
fn union_52_36() {
    union(52, 36)
}
#[test]
fn delta_52_37() {
    delta(52, 37)
}
#[test]
fn union_52_37() {
    union(52, 37)
}
#[test]
fn delta_52_38() {
    delta(52, 38)
}
#[test]
fn union_52_38() {
    union(52, 38)
}
#[test]
fn delta_52_39() {
    delta(52, 39)
}
#[test]
fn union_52_39() {
    union(52, 39)
}
#[test]
fn delta_52_40() {
    delta(52, 40)
}
#[test]
fn union_52_40() {
    union(52, 40)
}
#[test]
fn delta_52_41() {
    delta(52, 41)
}
#[test]
fn union_52_41() {
    union(52, 41)
}
#[test]
fn delta_52_42() {
    delta(52, 42)
}
#[test]
fn union_52_42() {
    union(52, 42)
}
#[test]
fn delta_52_43() {
    delta(52, 43)
}
#[test]
fn union_52_43() {
    union(52, 43)
}
#[test]
fn delta_52_44() {
    delta(52, 44)
}
#[test]
fn union_52_44() {
    union(52, 44)
}
#[test]
fn delta_52_45() {
    delta(52, 45)
}
#[test]
fn union_52_45() {
    union(52, 45)
}
#[test]
fn delta_52_46() {
    delta(52, 46)
}
#[test]
fn union_52_46() {
    union(52, 46)
}
#[test]
fn delta_52_47() {
    delta(52, 47)
}
#[test]
fn union_52_47() {
    union(52, 47)
}
#[test]
fn delta_52_48() {
    delta(52, 48)
}
#[test]
fn union_52_48() {
    union(52, 48)
}
#[test]
fn delta_52_49() {
    delta(52, 49)
}
#[test]
fn union_52_49() {
    union(52, 49)
}
#[test]
fn delta_52_50() {
    delta(52, 50)
}
#[test]
fn union_52_50() {
    union(52, 50)
}
#[test]
fn delta_52_51() {
    delta(52, 51)
}
#[test]
fn union_52_51() {
    union(52, 51)
}
#[test]
fn delta_52_52() {
    delta(52, 52)
}
#[test]
fn union_52_52() {
    union(52, 52)
}
#[test]
fn delta_52_53() {
    delta(52, 53)
}
#[test]
fn union_52_53() {
    union(52, 53)
}
#[test]
fn delta_52_54() {
    delta(52, 54)
}
#[test]
fn union_52_54() {
    union(52, 54)
}
#[test]
fn delta_52_55() {
    delta(52, 55)
}
#[test]
fn union_52_55() {
    union(52, 55)
}
#[test]
fn delta_52_56() {
    delta(52, 56)
}
#[test]
fn union_52_56() {
    union(52, 56)
}
#[test]
fn delta_52_57() {
    delta(52, 57)
}
#[test]
fn union_52_57() {
    union(52, 57)
}
#[test]
fn delta_52_58() {
    delta(52, 58)
}
#[test]
fn union_52_58() {
    union(52, 58)
}
#[test]
fn delta_52_59() {
    delta(52, 59)
}
#[test]
fn union_52_59() {
    union(52, 59)
}
#[test]
fn delta_52_60() {
    delta(52, 60)
}
#[test]
fn union_52_60() {
    union(52, 60)
}
#[test]
fn delta_52_61() {
    delta(52, 61)
}
#[test]
fn union_52_61() {
    union(52, 61)
}
#[test]
fn delta_52_62() {
    delta(52, 62)
}
#[test]
fn union_52_62() {
    union(52, 62)
}
#[test]
fn delta_52_63() {
    delta(52, 63)
}
#[test]
fn union_52_63() {
    union(52, 63)
}
#[test]
fn delta_53_00() {
    delta(53, 0)
}
#[test]
fn union_53_00() {
    union(53, 0)
}
#[test]
fn delta_53_01() {
    delta(53, 1)
}
#[test]
fn union_53_01() {
    union(53, 1)
}
#[test]
fn delta_53_02() {
    delta(53, 2)
}
#[test]
fn union_53_02() {
    union(53, 2)
}
#[test]
fn delta_53_03() {
    delta(53, 3)
}
#[test]
fn union_53_03() {
    union(53, 3)
}
#[test]
fn delta_53_04() {
    delta(53, 4)
}
#[test]
fn union_53_04() {
    union(53, 4)
}
#[test]
fn delta_53_05() {
    delta(53, 5)
}
#[test]
fn union_53_05() {
    union(53, 5)
}
#[test]
fn delta_53_06() {
    delta(53, 6)
}
#[test]
fn union_53_06() {
    union(53, 6)
}
#[test]
fn delta_53_07() {
    delta(53, 7)
}
#[test]
fn union_53_07() {
    union(53, 7)
}
#[test]
fn delta_53_08() {
    delta(53, 8)
}
#[test]
fn union_53_08() {
    union(53, 8)
}
#[test]
fn delta_53_09() {
    delta(53, 9)
}
#[test]
fn union_53_09() {
    union(53, 9)
}
#[test]
fn delta_53_10() {
    delta(53, 10)
}
#[test]
fn union_53_10() {
    union(53, 10)
}
#[test]
fn delta_53_11() {
    delta(53, 11)
}
#[test]
fn union_53_11() {
    union(53, 11)
}
#[test]
fn delta_53_12() {
    delta(53, 12)
}
#[test]
fn union_53_12() {
    union(53, 12)
}
#[test]
fn delta_53_13() {
    delta(53, 13)
}
#[test]
fn union_53_13() {
    union(53, 13)
}
#[test]
fn delta_53_14() {
    delta(53, 14)
}
#[test]
fn union_53_14() {
    union(53, 14)
}
#[test]
fn delta_53_15() {
    delta(53, 15)
}
#[test]
fn union_53_15() {
    union(53, 15)
}
#[test]
fn delta_53_16() {
    delta(53, 16)
}
#[test]
fn union_53_16() {
    union(53, 16)
}
#[test]
fn delta_53_17() {
    delta(53, 17)
}
#[test]
fn union_53_17() {
    union(53, 17)
}
#[test]
fn delta_53_18() {
    delta(53, 18)
}
#[test]
fn union_53_18() {
    union(53, 18)
}
#[test]
fn delta_53_19() {
    delta(53, 19)
}
#[test]
fn union_53_19() {
    union(53, 19)
}
#[test]
fn delta_53_20() {
    delta(53, 20)
}
#[test]
fn union_53_20() {
    union(53, 20)
}
#[test]
fn delta_53_21() {
    delta(53, 21)
}
#[test]
fn union_53_21() {
    union(53, 21)
}
#[test]
fn delta_53_22() {
    delta(53, 22)
}
#[test]
fn union_53_22() {
    union(53, 22)
}
#[test]
fn delta_53_23() {
    delta(53, 23)
}
#[test]
fn union_53_23() {
    union(53, 23)
}
#[test]
fn delta_53_24() {
    delta(53, 24)
}
#[test]
fn union_53_24() {
    union(53, 24)
}
#[test]
fn delta_53_25() {
    delta(53, 25)
}
#[test]
fn union_53_25() {
    union(53, 25)
}
#[test]
fn delta_53_26() {
    delta(53, 26)
}
#[test]
fn union_53_26() {
    union(53, 26)
}
#[test]
fn delta_53_27() {
    delta(53, 27)
}
#[test]
fn union_53_27() {
    union(53, 27)
}
#[test]
fn delta_53_28() {
    delta(53, 28)
}
#[test]
fn union_53_28() {
    union(53, 28)
}
#[test]
fn delta_53_29() {
    delta(53, 29)
}
#[test]
fn union_53_29() {
    union(53, 29)
}
#[test]
fn delta_53_30() {
    delta(53, 30)
}
#[test]
fn union_53_30() {
    union(53, 30)
}
#[test]
fn delta_53_31() {
    delta(53, 31)
}
#[test]
fn union_53_31() {
    union(53, 31)
}
#[test]
fn delta_53_32() {
    delta(53, 32)
}
#[test]
fn union_53_32() {
    union(53, 32)
}
#[test]
fn delta_53_33() {
    delta(53, 33)
}
#[test]
fn union_53_33() {
    union(53, 33)
}
#[test]
fn delta_53_34() {
    delta(53, 34)
}
#[test]
fn union_53_34() {
    union(53, 34)
}
#[test]
fn delta_53_35() {
    delta(53, 35)
}
#[test]
fn union_53_35() {
    union(53, 35)
}
#[test]
fn delta_53_36() {
    delta(53, 36)
}
#[test]
fn union_53_36() {
    union(53, 36)
}
#[test]
fn delta_53_37() {
    delta(53, 37)
}
#[test]
fn union_53_37() {
    union(53, 37)
}
#[test]
fn delta_53_38() {
    delta(53, 38)
}
#[test]
fn union_53_38() {
    union(53, 38)
}
#[test]
fn delta_53_39() {
    delta(53, 39)
}
#[test]
fn union_53_39() {
    union(53, 39)
}
#[test]
fn delta_53_40() {
    delta(53, 40)
}
#[test]
fn union_53_40() {
    union(53, 40)
}
#[test]
fn delta_53_41() {
    delta(53, 41)
}
#[test]
fn union_53_41() {
    union(53, 41)
}
#[test]
fn delta_53_42() {
    delta(53, 42)
}
#[test]
fn union_53_42() {
    union(53, 42)
}
#[test]
fn delta_53_43() {
    delta(53, 43)
}
#[test]
fn union_53_43() {
    union(53, 43)
}
#[test]
fn delta_53_44() {
    delta(53, 44)
}
#[test]
fn union_53_44() {
    union(53, 44)
}
#[test]
fn delta_53_45() {
    delta(53, 45)
}
#[test]
fn union_53_45() {
    union(53, 45)
}
#[test]
fn delta_53_46() {
    delta(53, 46)
}
#[test]
fn union_53_46() {
    union(53, 46)
}
#[test]
fn delta_53_47() {
    delta(53, 47)
}
#[test]
fn union_53_47() {
    union(53, 47)
}
#[test]
fn delta_53_48() {
    delta(53, 48)
}
#[test]
fn union_53_48() {
    union(53, 48)
}
#[test]
fn delta_53_49() {
    delta(53, 49)
}
#[test]
fn union_53_49() {
    union(53, 49)
}
#[test]
fn delta_53_50() {
    delta(53, 50)
}
#[test]
fn union_53_50() {
    union(53, 50)
}
#[test]
fn delta_53_51() {
    delta(53, 51)
}
#[test]
fn union_53_51() {
    union(53, 51)
}
#[test]
fn delta_53_52() {
    delta(53, 52)
}
#[test]
fn union_53_52() {
    union(53, 52)
}
#[test]
fn delta_53_53() {
    delta(53, 53)
}
#[test]
fn union_53_53() {
    union(53, 53)
}
#[test]
fn delta_53_54() {
    delta(53, 54)
}
#[test]
fn union_53_54() {
    union(53, 54)
}
#[test]
fn delta_53_55() {
    delta(53, 55)
}
#[test]
fn union_53_55() {
    union(53, 55)
}
#[test]
fn delta_53_56() {
    delta(53, 56)
}
#[test]
fn union_53_56() {
    union(53, 56)
}
#[test]
fn delta_53_57() {
    delta(53, 57)
}
#[test]
fn union_53_57() {
    union(53, 57)
}
#[test]
fn delta_53_58() {
    delta(53, 58)
}
#[test]
fn union_53_58() {
    union(53, 58)
}
#[test]
fn delta_53_59() {
    delta(53, 59)
}
#[test]
fn union_53_59() {
    union(53, 59)
}
#[test]
fn delta_53_60() {
    delta(53, 60)
}
#[test]
fn union_53_60() {
    union(53, 60)
}
#[test]
fn delta_53_61() {
    delta(53, 61)
}
#[test]
fn union_53_61() {
    union(53, 61)
}
#[test]
fn delta_53_62() {
    delta(53, 62)
}
#[test]
fn union_53_62() {
    union(53, 62)
}
#[test]
fn delta_53_63() {
    delta(53, 63)
}
#[test]
fn union_53_63() {
    union(53, 63)
}
#[test]
fn delta_54_00() {
    delta(54, 0)
}
#[test]
fn union_54_00() {
    union(54, 0)
}
#[test]
fn delta_54_01() {
    delta(54, 1)
}
#[test]
fn union_54_01() {
    union(54, 1)
}
#[test]
fn delta_54_02() {
    delta(54, 2)
}
#[test]
fn union_54_02() {
    union(54, 2)
}
#[test]
fn delta_54_03() {
    delta(54, 3)
}
#[test]
fn union_54_03() {
    union(54, 3)
}
#[test]
fn delta_54_04() {
    delta(54, 4)
}
#[test]
fn union_54_04() {
    union(54, 4)
}
#[test]
fn delta_54_05() {
    delta(54, 5)
}
#[test]
fn union_54_05() {
    union(54, 5)
}
#[test]
fn delta_54_06() {
    delta(54, 6)
}
#[test]
fn union_54_06() {
    union(54, 6)
}
#[test]
fn delta_54_07() {
    delta(54, 7)
}
#[test]
fn union_54_07() {
    union(54, 7)
}
#[test]
fn delta_54_08() {
    delta(54, 8)
}
#[test]
fn union_54_08() {
    union(54, 8)
}
#[test]
fn delta_54_09() {
    delta(54, 9)
}
#[test]
fn union_54_09() {
    union(54, 9)
}
#[test]
fn delta_54_10() {
    delta(54, 10)
}
#[test]
fn union_54_10() {
    union(54, 10)
}
#[test]
fn delta_54_11() {
    delta(54, 11)
}
#[test]
fn union_54_11() {
    union(54, 11)
}
#[test]
fn delta_54_12() {
    delta(54, 12)
}
#[test]
fn union_54_12() {
    union(54, 12)
}
#[test]
fn delta_54_13() {
    delta(54, 13)
}
#[test]
fn union_54_13() {
    union(54, 13)
}
#[test]
fn delta_54_14() {
    delta(54, 14)
}
#[test]
fn union_54_14() {
    union(54, 14)
}
#[test]
fn delta_54_15() {
    delta(54, 15)
}
#[test]
fn union_54_15() {
    union(54, 15)
}
#[test]
fn delta_54_16() {
    delta(54, 16)
}
#[test]
fn union_54_16() {
    union(54, 16)
}
#[test]
fn delta_54_17() {
    delta(54, 17)
}
#[test]
fn union_54_17() {
    union(54, 17)
}
#[test]
fn delta_54_18() {
    delta(54, 18)
}
#[test]
fn union_54_18() {
    union(54, 18)
}
#[test]
fn delta_54_19() {
    delta(54, 19)
}
#[test]
fn union_54_19() {
    union(54, 19)
}
#[test]
fn delta_54_20() {
    delta(54, 20)
}
#[test]
fn union_54_20() {
    union(54, 20)
}
#[test]
fn delta_54_21() {
    delta(54, 21)
}
#[test]
fn union_54_21() {
    union(54, 21)
}
#[test]
fn delta_54_22() {
    delta(54, 22)
}
#[test]
fn union_54_22() {
    union(54, 22)
}
#[test]
fn delta_54_23() {
    delta(54, 23)
}
#[test]
fn union_54_23() {
    union(54, 23)
}
#[test]
fn delta_54_24() {
    delta(54, 24)
}
#[test]
fn union_54_24() {
    union(54, 24)
}
#[test]
fn delta_54_25() {
    delta(54, 25)
}
#[test]
fn union_54_25() {
    union(54, 25)
}
#[test]
fn delta_54_26() {
    delta(54, 26)
}
#[test]
fn union_54_26() {
    union(54, 26)
}
#[test]
fn delta_54_27() {
    delta(54, 27)
}
#[test]
fn union_54_27() {
    union(54, 27)
}
#[test]
fn delta_54_28() {
    delta(54, 28)
}
#[test]
fn union_54_28() {
    union(54, 28)
}
#[test]
fn delta_54_29() {
    delta(54, 29)
}
#[test]
fn union_54_29() {
    union(54, 29)
}
#[test]
fn delta_54_30() {
    delta(54, 30)
}
#[test]
fn union_54_30() {
    union(54, 30)
}
#[test]
fn delta_54_31() {
    delta(54, 31)
}
#[test]
fn union_54_31() {
    union(54, 31)
}
#[test]
fn delta_54_32() {
    delta(54, 32)
}
#[test]
fn union_54_32() {
    union(54, 32)
}
#[test]
fn delta_54_33() {
    delta(54, 33)
}
#[test]
fn union_54_33() {
    union(54, 33)
}
#[test]
fn delta_54_34() {
    delta(54, 34)
}
#[test]
fn union_54_34() {
    union(54, 34)
}
#[test]
fn delta_54_35() {
    delta(54, 35)
}
#[test]
fn union_54_35() {
    union(54, 35)
}
#[test]
fn delta_54_36() {
    delta(54, 36)
}
#[test]
fn union_54_36() {
    union(54, 36)
}
#[test]
fn delta_54_37() {
    delta(54, 37)
}
#[test]
fn union_54_37() {
    union(54, 37)
}
#[test]
fn delta_54_38() {
    delta(54, 38)
}
#[test]
fn union_54_38() {
    union(54, 38)
}
#[test]
fn delta_54_39() {
    delta(54, 39)
}
#[test]
fn union_54_39() {
    union(54, 39)
}
#[test]
fn delta_54_40() {
    delta(54, 40)
}
#[test]
fn union_54_40() {
    union(54, 40)
}
#[test]
fn delta_54_41() {
    delta(54, 41)
}
#[test]
fn union_54_41() {
    union(54, 41)
}
#[test]
fn delta_54_42() {
    delta(54, 42)
}
#[test]
fn union_54_42() {
    union(54, 42)
}
#[test]
fn delta_54_43() {
    delta(54, 43)
}
#[test]
fn union_54_43() {
    union(54, 43)
}
#[test]
fn delta_54_44() {
    delta(54, 44)
}
#[test]
fn union_54_44() {
    union(54, 44)
}
#[test]
fn delta_54_45() {
    delta(54, 45)
}
#[test]
fn union_54_45() {
    union(54, 45)
}
#[test]
fn delta_54_46() {
    delta(54, 46)
}
#[test]
fn union_54_46() {
    union(54, 46)
}
#[test]
fn delta_54_47() {
    delta(54, 47)
}
#[test]
fn union_54_47() {
    union(54, 47)
}
#[test]
fn delta_54_48() {
    delta(54, 48)
}
#[test]
fn union_54_48() {
    union(54, 48)
}
#[test]
fn delta_54_49() {
    delta(54, 49)
}
#[test]
fn union_54_49() {
    union(54, 49)
}
#[test]
fn delta_54_50() {
    delta(54, 50)
}
#[test]
fn union_54_50() {
    union(54, 50)
}
#[test]
fn delta_54_51() {
    delta(54, 51)
}
#[test]
fn union_54_51() {
    union(54, 51)
}
#[test]
fn delta_54_52() {
    delta(54, 52)
}
#[test]
fn union_54_52() {
    union(54, 52)
}
#[test]
fn delta_54_53() {
    delta(54, 53)
}
#[test]
fn union_54_53() {
    union(54, 53)
}
#[test]
fn delta_54_54() {
    delta(54, 54)
}
#[test]
fn union_54_54() {
    union(54, 54)
}
#[test]
fn delta_54_55() {
    delta(54, 55)
}
#[test]
fn union_54_55() {
    union(54, 55)
}
#[test]
fn delta_54_56() {
    delta(54, 56)
}
#[test]
fn union_54_56() {
    union(54, 56)
}
#[test]
fn delta_54_57() {
    delta(54, 57)
}
#[test]
fn union_54_57() {
    union(54, 57)
}
#[test]
fn delta_54_58() {
    delta(54, 58)
}
#[test]
fn union_54_58() {
    union(54, 58)
}
#[test]
fn delta_54_59() {
    delta(54, 59)
}
#[test]
fn union_54_59() {
    union(54, 59)
}
#[test]
fn delta_54_60() {
    delta(54, 60)
}
#[test]
fn union_54_60() {
    union(54, 60)
}
#[test]
fn delta_54_61() {
    delta(54, 61)
}
#[test]
fn union_54_61() {
    union(54, 61)
}
#[test]
fn delta_54_62() {
    delta(54, 62)
}
#[test]
fn union_54_62() {
    union(54, 62)
}
#[test]
fn delta_54_63() {
    delta(54, 63)
}
#[test]
fn union_54_63() {
    union(54, 63)
}
#[test]
fn delta_55_00() {
    delta(55, 0)
}
#[test]
fn union_55_00() {
    union(55, 0)
}
#[test]
fn delta_55_01() {
    delta(55, 1)
}
#[test]
fn union_55_01() {
    union(55, 1)
}
#[test]
fn delta_55_02() {
    delta(55, 2)
}
#[test]
fn union_55_02() {
    union(55, 2)
}
#[test]
fn delta_55_03() {
    delta(55, 3)
}
#[test]
fn union_55_03() {
    union(55, 3)
}
#[test]
fn delta_55_04() {
    delta(55, 4)
}
#[test]
fn union_55_04() {
    union(55, 4)
}
#[test]
fn delta_55_05() {
    delta(55, 5)
}
#[test]
fn union_55_05() {
    union(55, 5)
}
#[test]
fn delta_55_06() {
    delta(55, 6)
}
#[test]
fn union_55_06() {
    union(55, 6)
}
#[test]
fn delta_55_07() {
    delta(55, 7)
}
#[test]
fn union_55_07() {
    union(55, 7)
}
#[test]
fn delta_55_08() {
    delta(55, 8)
}
#[test]
fn union_55_08() {
    union(55, 8)
}
#[test]
fn delta_55_09() {
    delta(55, 9)
}
#[test]
fn union_55_09() {
    union(55, 9)
}
#[test]
fn delta_55_10() {
    delta(55, 10)
}
#[test]
fn union_55_10() {
    union(55, 10)
}
#[test]
fn delta_55_11() {
    delta(55, 11)
}
#[test]
fn union_55_11() {
    union(55, 11)
}
#[test]
fn delta_55_12() {
    delta(55, 12)
}
#[test]
fn union_55_12() {
    union(55, 12)
}
#[test]
fn delta_55_13() {
    delta(55, 13)
}
#[test]
fn union_55_13() {
    union(55, 13)
}
#[test]
fn delta_55_14() {
    delta(55, 14)
}
#[test]
fn union_55_14() {
    union(55, 14)
}
#[test]
fn delta_55_15() {
    delta(55, 15)
}
#[test]
fn union_55_15() {
    union(55, 15)
}
#[test]
fn delta_55_16() {
    delta(55, 16)
}
#[test]
fn union_55_16() {
    union(55, 16)
}
#[test]
fn delta_55_17() {
    delta(55, 17)
}
#[test]
fn union_55_17() {
    union(55, 17)
}
#[test]
fn delta_55_18() {
    delta(55, 18)
}
#[test]
fn union_55_18() {
    union(55, 18)
}
#[test]
fn delta_55_19() {
    delta(55, 19)
}
#[test]
fn union_55_19() {
    union(55, 19)
}
#[test]
fn delta_55_20() {
    delta(55, 20)
}
#[test]
fn union_55_20() {
    union(55, 20)
}
#[test]
fn delta_55_21() {
    delta(55, 21)
}
#[test]
fn union_55_21() {
    union(55, 21)
}
#[test]
fn delta_55_22() {
    delta(55, 22)
}
#[test]
fn union_55_22() {
    union(55, 22)
}
#[test]
fn delta_55_23() {
    delta(55, 23)
}
#[test]
fn union_55_23() {
    union(55, 23)
}
#[test]
fn delta_55_24() {
    delta(55, 24)
}
#[test]
fn union_55_24() {
    union(55, 24)
}
#[test]
fn delta_55_25() {
    delta(55, 25)
}
#[test]
fn union_55_25() {
    union(55, 25)
}
#[test]
fn delta_55_26() {
    delta(55, 26)
}
#[test]
fn union_55_26() {
    union(55, 26)
}
#[test]
fn delta_55_27() {
    delta(55, 27)
}
#[test]
fn union_55_27() {
    union(55, 27)
}
#[test]
fn delta_55_28() {
    delta(55, 28)
}
#[test]
fn union_55_28() {
    union(55, 28)
}
#[test]
fn delta_55_29() {
    delta(55, 29)
}
#[test]
fn union_55_29() {
    union(55, 29)
}
#[test]
fn delta_55_30() {
    delta(55, 30)
}
#[test]
fn union_55_30() {
    union(55, 30)
}
#[test]
fn delta_55_31() {
    delta(55, 31)
}
#[test]
fn union_55_31() {
    union(55, 31)
}
#[test]
fn delta_55_32() {
    delta(55, 32)
}
#[test]
fn union_55_32() {
    union(55, 32)
}
#[test]
fn delta_55_33() {
    delta(55, 33)
}
#[test]
fn union_55_33() {
    union(55, 33)
}
#[test]
fn delta_55_34() {
    delta(55, 34)
}
#[test]
fn union_55_34() {
    union(55, 34)
}
#[test]
fn delta_55_35() {
    delta(55, 35)
}
#[test]
fn union_55_35() {
    union(55, 35)
}
#[test]
fn delta_55_36() {
    delta(55, 36)
}
#[test]
fn union_55_36() {
    union(55, 36)
}
#[test]
fn delta_55_37() {
    delta(55, 37)
}
#[test]
fn union_55_37() {
    union(55, 37)
}
#[test]
fn delta_55_38() {
    delta(55, 38)
}
#[test]
fn union_55_38() {
    union(55, 38)
}
#[test]
fn delta_55_39() {
    delta(55, 39)
}
#[test]
fn union_55_39() {
    union(55, 39)
}
#[test]
fn delta_55_40() {
    delta(55, 40)
}
#[test]
fn union_55_40() {
    union(55, 40)
}
#[test]
fn delta_55_41() {
    delta(55, 41)
}
#[test]
fn union_55_41() {
    union(55, 41)
}
#[test]
fn delta_55_42() {
    delta(55, 42)
}
#[test]
fn union_55_42() {
    union(55, 42)
}
#[test]
fn delta_55_43() {
    delta(55, 43)
}
#[test]
fn union_55_43() {
    union(55, 43)
}
#[test]
fn delta_55_44() {
    delta(55, 44)
}
#[test]
fn union_55_44() {
    union(55, 44)
}
#[test]
fn delta_55_45() {
    delta(55, 45)
}
#[test]
fn union_55_45() {
    union(55, 45)
}
#[test]
fn delta_55_46() {
    delta(55, 46)
}
#[test]
fn union_55_46() {
    union(55, 46)
}
#[test]
fn delta_55_47() {
    delta(55, 47)
}
#[test]
fn union_55_47() {
    union(55, 47)
}
#[test]
fn delta_55_48() {
    delta(55, 48)
}
#[test]
fn union_55_48() {
    union(55, 48)
}
#[test]
fn delta_55_49() {
    delta(55, 49)
}
#[test]
fn union_55_49() {
    union(55, 49)
}
#[test]
fn delta_55_50() {
    delta(55, 50)
}
#[test]
fn union_55_50() {
    union(55, 50)
}
#[test]
fn delta_55_51() {
    delta(55, 51)
}
#[test]
fn union_55_51() {
    union(55, 51)
}
#[test]
fn delta_55_52() {
    delta(55, 52)
}
#[test]
fn union_55_52() {
    union(55, 52)
}
#[test]
fn delta_55_53() {
    delta(55, 53)
}
#[test]
fn union_55_53() {
    union(55, 53)
}
#[test]
fn delta_55_54() {
    delta(55, 54)
}
#[test]
fn union_55_54() {
    union(55, 54)
}
#[test]
fn delta_55_55() {
    delta(55, 55)
}
#[test]
fn union_55_55() {
    union(55, 55)
}
#[test]
fn delta_55_56() {
    delta(55, 56)
}
#[test]
fn union_55_56() {
    union(55, 56)
}
#[test]
fn delta_55_57() {
    delta(55, 57)
}
#[test]
fn union_55_57() {
    union(55, 57)
}
#[test]
fn delta_55_58() {
    delta(55, 58)
}
#[test]
fn union_55_58() {
    union(55, 58)
}
#[test]
fn delta_55_59() {
    delta(55, 59)
}
#[test]
fn union_55_59() {
    union(55, 59)
}
#[test]
fn delta_55_60() {
    delta(55, 60)
}
#[test]
fn union_55_60() {
    union(55, 60)
}
#[test]
fn delta_55_61() {
    delta(55, 61)
}
#[test]
fn union_55_61() {
    union(55, 61)
}
#[test]
fn delta_55_62() {
    delta(55, 62)
}
#[test]
fn union_55_62() {
    union(55, 62)
}
#[test]
fn delta_55_63() {
    delta(55, 63)
}
#[test]
fn union_55_63() {
    union(55, 63)
}
#[test]
fn delta_56_00() {
    delta(56, 0)
}
#[test]
fn union_56_00() {
    union(56, 0)
}
#[test]
fn delta_56_01() {
    delta(56, 1)
}
#[test]
fn union_56_01() {
    union(56, 1)
}
#[test]
fn delta_56_02() {
    delta(56, 2)
}
#[test]
fn union_56_02() {
    union(56, 2)
}
#[test]
fn delta_56_03() {
    delta(56, 3)
}
#[test]
fn union_56_03() {
    union(56, 3)
}
#[test]
fn delta_56_04() {
    delta(56, 4)
}
#[test]
fn union_56_04() {
    union(56, 4)
}
#[test]
fn delta_56_05() {
    delta(56, 5)
}
#[test]
fn union_56_05() {
    union(56, 5)
}
#[test]
fn delta_56_06() {
    delta(56, 6)
}
#[test]
fn union_56_06() {
    union(56, 6)
}
#[test]
fn delta_56_07() {
    delta(56, 7)
}
#[test]
fn union_56_07() {
    union(56, 7)
}
#[test]
fn delta_56_08() {
    delta(56, 8)
}
#[test]
fn union_56_08() {
    union(56, 8)
}
#[test]
fn delta_56_09() {
    delta(56, 9)
}
#[test]
fn union_56_09() {
    union(56, 9)
}
#[test]
fn delta_56_10() {
    delta(56, 10)
}
#[test]
fn union_56_10() {
    union(56, 10)
}
#[test]
fn delta_56_11() {
    delta(56, 11)
}
#[test]
fn union_56_11() {
    union(56, 11)
}
#[test]
fn delta_56_12() {
    delta(56, 12)
}
#[test]
fn union_56_12() {
    union(56, 12)
}
#[test]
fn delta_56_13() {
    delta(56, 13)
}
#[test]
fn union_56_13() {
    union(56, 13)
}
#[test]
fn delta_56_14() {
    delta(56, 14)
}
#[test]
fn union_56_14() {
    union(56, 14)
}
#[test]
fn delta_56_15() {
    delta(56, 15)
}
#[test]
fn union_56_15() {
    union(56, 15)
}
#[test]
fn delta_56_16() {
    delta(56, 16)
}
#[test]
fn union_56_16() {
    union(56, 16)
}
#[test]
fn delta_56_17() {
    delta(56, 17)
}
#[test]
fn union_56_17() {
    union(56, 17)
}
#[test]
fn delta_56_18() {
    delta(56, 18)
}
#[test]
fn union_56_18() {
    union(56, 18)
}
#[test]
fn delta_56_19() {
    delta(56, 19)
}
#[test]
fn union_56_19() {
    union(56, 19)
}
#[test]
fn delta_56_20() {
    delta(56, 20)
}
#[test]
fn union_56_20() {
    union(56, 20)
}
#[test]
fn delta_56_21() {
    delta(56, 21)
}
#[test]
fn union_56_21() {
    union(56, 21)
}
#[test]
fn delta_56_22() {
    delta(56, 22)
}
#[test]
fn union_56_22() {
    union(56, 22)
}
#[test]
fn delta_56_23() {
    delta(56, 23)
}
#[test]
fn union_56_23() {
    union(56, 23)
}
#[test]
fn delta_56_24() {
    delta(56, 24)
}
#[test]
fn union_56_24() {
    union(56, 24)
}
#[test]
fn delta_56_25() {
    delta(56, 25)
}
#[test]
fn union_56_25() {
    union(56, 25)
}
#[test]
fn delta_56_26() {
    delta(56, 26)
}
#[test]
fn union_56_26() {
    union(56, 26)
}
#[test]
fn delta_56_27() {
    delta(56, 27)
}
#[test]
fn union_56_27() {
    union(56, 27)
}
#[test]
fn delta_56_28() {
    delta(56, 28)
}
#[test]
fn union_56_28() {
    union(56, 28)
}
#[test]
fn delta_56_29() {
    delta(56, 29)
}
#[test]
fn union_56_29() {
    union(56, 29)
}
#[test]
fn delta_56_30() {
    delta(56, 30)
}
#[test]
fn union_56_30() {
    union(56, 30)
}
#[test]
fn delta_56_31() {
    delta(56, 31)
}
#[test]
fn union_56_31() {
    union(56, 31)
}
#[test]
fn delta_56_32() {
    delta(56, 32)
}
#[test]
fn union_56_32() {
    union(56, 32)
}
#[test]
fn delta_56_33() {
    delta(56, 33)
}
#[test]
fn union_56_33() {
    union(56, 33)
}
#[test]
fn delta_56_34() {
    delta(56, 34)
}
#[test]
fn union_56_34() {
    union(56, 34)
}
#[test]
fn delta_56_35() {
    delta(56, 35)
}
#[test]
fn union_56_35() {
    union(56, 35)
}
#[test]
fn delta_56_36() {
    delta(56, 36)
}
#[test]
fn union_56_36() {
    union(56, 36)
}
#[test]
fn delta_56_37() {
    delta(56, 37)
}
#[test]
fn union_56_37() {
    union(56, 37)
}
#[test]
fn delta_56_38() {
    delta(56, 38)
}
#[test]
fn union_56_38() {
    union(56, 38)
}
#[test]
fn delta_56_39() {
    delta(56, 39)
}
#[test]
fn union_56_39() {
    union(56, 39)
}
#[test]
fn delta_56_40() {
    delta(56, 40)
}
#[test]
fn union_56_40() {
    union(56, 40)
}
#[test]
fn delta_56_41() {
    delta(56, 41)
}
#[test]
fn union_56_41() {
    union(56, 41)
}
#[test]
fn delta_56_42() {
    delta(56, 42)
}
#[test]
fn union_56_42() {
    union(56, 42)
}
#[test]
fn delta_56_43() {
    delta(56, 43)
}
#[test]
fn union_56_43() {
    union(56, 43)
}
#[test]
fn delta_56_44() {
    delta(56, 44)
}
#[test]
fn union_56_44() {
    union(56, 44)
}
#[test]
fn delta_56_45() {
    delta(56, 45)
}
#[test]
fn union_56_45() {
    union(56, 45)
}
#[test]
fn delta_56_46() {
    delta(56, 46)
}
#[test]
fn union_56_46() {
    union(56, 46)
}
#[test]
fn delta_56_47() {
    delta(56, 47)
}
#[test]
fn union_56_47() {
    union(56, 47)
}
#[test]
fn delta_56_48() {
    delta(56, 48)
}
#[test]
fn union_56_48() {
    union(56, 48)
}
#[test]
fn delta_56_49() {
    delta(56, 49)
}
#[test]
fn union_56_49() {
    union(56, 49)
}
#[test]
fn delta_56_50() {
    delta(56, 50)
}
#[test]
fn union_56_50() {
    union(56, 50)
}
#[test]
fn delta_56_51() {
    delta(56, 51)
}
#[test]
fn union_56_51() {
    union(56, 51)
}
#[test]
fn delta_56_52() {
    delta(56, 52)
}
#[test]
fn union_56_52() {
    union(56, 52)
}
#[test]
fn delta_56_53() {
    delta(56, 53)
}
#[test]
fn union_56_53() {
    union(56, 53)
}
#[test]
fn delta_56_54() {
    delta(56, 54)
}
#[test]
fn union_56_54() {
    union(56, 54)
}
#[test]
fn delta_56_55() {
    delta(56, 55)
}
#[test]
fn union_56_55() {
    union(56, 55)
}
#[test]
fn delta_56_56() {
    delta(56, 56)
}
#[test]
fn union_56_56() {
    union(56, 56)
}
#[test]
fn delta_56_57() {
    delta(56, 57)
}
#[test]
fn union_56_57() {
    union(56, 57)
}
#[test]
fn delta_56_58() {
    delta(56, 58)
}
#[test]
fn union_56_58() {
    union(56, 58)
}
#[test]
fn delta_56_59() {
    delta(56, 59)
}
#[test]
fn union_56_59() {
    union(56, 59)
}
#[test]
fn delta_56_60() {
    delta(56, 60)
}
#[test]
fn union_56_60() {
    union(56, 60)
}
#[test]
fn delta_56_61() {
    delta(56, 61)
}
#[test]
fn union_56_61() {
    union(56, 61)
}
#[test]
fn delta_56_62() {
    delta(56, 62)
}
#[test]
fn union_56_62() {
    union(56, 62)
}
#[test]
fn delta_56_63() {
    delta(56, 63)
}
#[test]
fn union_56_63() {
    union(56, 63)
}
#[test]
fn delta_57_00() {
    delta(57, 0)
}
#[test]
fn union_57_00() {
    union(57, 0)
}
#[test]
fn delta_57_01() {
    delta(57, 1)
}
#[test]
fn union_57_01() {
    union(57, 1)
}
#[test]
fn delta_57_02() {
    delta(57, 2)
}
#[test]
fn union_57_02() {
    union(57, 2)
}
#[test]
fn delta_57_03() {
    delta(57, 3)
}
#[test]
fn union_57_03() {
    union(57, 3)
}
#[test]
fn delta_57_04() {
    delta(57, 4)
}
#[test]
fn union_57_04() {
    union(57, 4)
}
#[test]
fn delta_57_05() {
    delta(57, 5)
}
#[test]
fn union_57_05() {
    union(57, 5)
}
#[test]
fn delta_57_06() {
    delta(57, 6)
}
#[test]
fn union_57_06() {
    union(57, 6)
}
#[test]
fn delta_57_07() {
    delta(57, 7)
}
#[test]
fn union_57_07() {
    union(57, 7)
}
#[test]
fn delta_57_08() {
    delta(57, 8)
}
#[test]
fn union_57_08() {
    union(57, 8)
}
#[test]
fn delta_57_09() {
    delta(57, 9)
}
#[test]
fn union_57_09() {
    union(57, 9)
}
#[test]
fn delta_57_10() {
    delta(57, 10)
}
#[test]
fn union_57_10() {
    union(57, 10)
}
#[test]
fn delta_57_11() {
    delta(57, 11)
}
#[test]
fn union_57_11() {
    union(57, 11)
}
#[test]
fn delta_57_12() {
    delta(57, 12)
}
#[test]
fn union_57_12() {
    union(57, 12)
}
#[test]
fn delta_57_13() {
    delta(57, 13)
}
#[test]
fn union_57_13() {
    union(57, 13)
}
#[test]
fn delta_57_14() {
    delta(57, 14)
}
#[test]
fn union_57_14() {
    union(57, 14)
}
#[test]
fn delta_57_15() {
    delta(57, 15)
}
#[test]
fn union_57_15() {
    union(57, 15)
}
#[test]
fn delta_57_16() {
    delta(57, 16)
}
#[test]
fn union_57_16() {
    union(57, 16)
}
#[test]
fn delta_57_17() {
    delta(57, 17)
}
#[test]
fn union_57_17() {
    union(57, 17)
}
#[test]
fn delta_57_18() {
    delta(57, 18)
}
#[test]
fn union_57_18() {
    union(57, 18)
}
#[test]
fn delta_57_19() {
    delta(57, 19)
}
#[test]
fn union_57_19() {
    union(57, 19)
}
#[test]
fn delta_57_20() {
    delta(57, 20)
}
#[test]
fn union_57_20() {
    union(57, 20)
}
#[test]
fn delta_57_21() {
    delta(57, 21)
}
#[test]
fn union_57_21() {
    union(57, 21)
}
#[test]
fn delta_57_22() {
    delta(57, 22)
}
#[test]
fn union_57_22() {
    union(57, 22)
}
#[test]
fn delta_57_23() {
    delta(57, 23)
}
#[test]
fn union_57_23() {
    union(57, 23)
}
#[test]
fn delta_57_24() {
    delta(57, 24)
}
#[test]
fn union_57_24() {
    union(57, 24)
}
#[test]
fn delta_57_25() {
    delta(57, 25)
}
#[test]
fn union_57_25() {
    union(57, 25)
}
#[test]
fn delta_57_26() {
    delta(57, 26)
}
#[test]
fn union_57_26() {
    union(57, 26)
}
#[test]
fn delta_57_27() {
    delta(57, 27)
}
#[test]
fn union_57_27() {
    union(57, 27)
}
#[test]
fn delta_57_28() {
    delta(57, 28)
}
#[test]
fn union_57_28() {
    union(57, 28)
}
#[test]
fn delta_57_29() {
    delta(57, 29)
}
#[test]
fn union_57_29() {
    union(57, 29)
}
#[test]
fn delta_57_30() {
    delta(57, 30)
}
#[test]
fn union_57_30() {
    union(57, 30)
}
#[test]
fn delta_57_31() {
    delta(57, 31)
}
#[test]
fn union_57_31() {
    union(57, 31)
}
#[test]
fn delta_57_32() {
    delta(57, 32)
}
#[test]
fn union_57_32() {
    union(57, 32)
}
#[test]
fn delta_57_33() {
    delta(57, 33)
}
#[test]
fn union_57_33() {
    union(57, 33)
}
#[test]
fn delta_57_34() {
    delta(57, 34)
}
#[test]
fn union_57_34() {
    union(57, 34)
}
#[test]
fn delta_57_35() {
    delta(57, 35)
}
#[test]
fn union_57_35() {
    union(57, 35)
}
#[test]
fn delta_57_36() {
    delta(57, 36)
}
#[test]
fn union_57_36() {
    union(57, 36)
}
#[test]
fn delta_57_37() {
    delta(57, 37)
}
#[test]
fn union_57_37() {
    union(57, 37)
}
#[test]
fn delta_57_38() {
    delta(57, 38)
}
#[test]
fn union_57_38() {
    union(57, 38)
}
#[test]
fn delta_57_39() {
    delta(57, 39)
}
#[test]
fn union_57_39() {
    union(57, 39)
}
#[test]
fn delta_57_40() {
    delta(57, 40)
}
#[test]
fn union_57_40() {
    union(57, 40)
}
#[test]
fn delta_57_41() {
    delta(57, 41)
}
#[test]
fn union_57_41() {
    union(57, 41)
}
#[test]
fn delta_57_42() {
    delta(57, 42)
}
#[test]
fn union_57_42() {
    union(57, 42)
}
#[test]
fn delta_57_43() {
    delta(57, 43)
}
#[test]
fn union_57_43() {
    union(57, 43)
}
#[test]
fn delta_57_44() {
    delta(57, 44)
}
#[test]
fn union_57_44() {
    union(57, 44)
}
#[test]
fn delta_57_45() {
    delta(57, 45)
}
#[test]
fn union_57_45() {
    union(57, 45)
}
#[test]
fn delta_57_46() {
    delta(57, 46)
}
#[test]
fn union_57_46() {
    union(57, 46)
}
#[test]
fn delta_57_47() {
    delta(57, 47)
}
#[test]
fn union_57_47() {
    union(57, 47)
}
#[test]
fn delta_57_48() {
    delta(57, 48)
}
#[test]
fn union_57_48() {
    union(57, 48)
}
#[test]
fn delta_57_49() {
    delta(57, 49)
}
#[test]
fn union_57_49() {
    union(57, 49)
}
#[test]
fn delta_57_50() {
    delta(57, 50)
}
#[test]
fn union_57_50() {
    union(57, 50)
}
#[test]
fn delta_57_51() {
    delta(57, 51)
}
#[test]
fn union_57_51() {
    union(57, 51)
}
#[test]
fn delta_57_52() {
    delta(57, 52)
}
#[test]
fn union_57_52() {
    union(57, 52)
}
#[test]
fn delta_57_53() {
    delta(57, 53)
}
#[test]
fn union_57_53() {
    union(57, 53)
}
#[test]
fn delta_57_54() {
    delta(57, 54)
}
#[test]
fn union_57_54() {
    union(57, 54)
}
#[test]
fn delta_57_55() {
    delta(57, 55)
}
#[test]
fn union_57_55() {
    union(57, 55)
}
#[test]
fn delta_57_56() {
    delta(57, 56)
}
#[test]
fn union_57_56() {
    union(57, 56)
}
#[test]
fn delta_57_57() {
    delta(57, 57)
}
#[test]
fn union_57_57() {
    union(57, 57)
}
#[test]
fn delta_57_58() {
    delta(57, 58)
}
#[test]
fn union_57_58() {
    union(57, 58)
}
#[test]
fn delta_57_59() {
    delta(57, 59)
}
#[test]
fn union_57_59() {
    union(57, 59)
}
#[test]
fn delta_57_60() {
    delta(57, 60)
}
#[test]
fn union_57_60() {
    union(57, 60)
}
#[test]
fn delta_57_61() {
    delta(57, 61)
}
#[test]
fn union_57_61() {
    union(57, 61)
}
#[test]
fn delta_57_62() {
    delta(57, 62)
}
#[test]
fn union_57_62() {
    union(57, 62)
}
#[test]
fn delta_57_63() {
    delta(57, 63)
}
#[test]
fn union_57_63() {
    union(57, 63)
}
#[test]
fn delta_58_00() {
    delta(58, 0)
}
#[test]
fn union_58_00() {
    union(58, 0)
}
#[test]
fn delta_58_01() {
    delta(58, 1)
}
#[test]
fn union_58_01() {
    union(58, 1)
}
#[test]
fn delta_58_02() {
    delta(58, 2)
}
#[test]
fn union_58_02() {
    union(58, 2)
}
#[test]
fn delta_58_03() {
    delta(58, 3)
}
#[test]
fn union_58_03() {
    union(58, 3)
}
#[test]
fn delta_58_04() {
    delta(58, 4)
}
#[test]
fn union_58_04() {
    union(58, 4)
}
#[test]
fn delta_58_05() {
    delta(58, 5)
}
#[test]
fn union_58_05() {
    union(58, 5)
}
#[test]
fn delta_58_06() {
    delta(58, 6)
}
#[test]
fn union_58_06() {
    union(58, 6)
}
#[test]
fn delta_58_07() {
    delta(58, 7)
}
#[test]
fn union_58_07() {
    union(58, 7)
}
#[test]
fn delta_58_08() {
    delta(58, 8)
}
#[test]
fn union_58_08() {
    union(58, 8)
}
#[test]
fn delta_58_09() {
    delta(58, 9)
}
#[test]
fn union_58_09() {
    union(58, 9)
}
#[test]
fn delta_58_10() {
    delta(58, 10)
}
#[test]
fn union_58_10() {
    union(58, 10)
}
#[test]
fn delta_58_11() {
    delta(58, 11)
}
#[test]
fn union_58_11() {
    union(58, 11)
}
#[test]
fn delta_58_12() {
    delta(58, 12)
}
#[test]
fn union_58_12() {
    union(58, 12)
}
#[test]
fn delta_58_13() {
    delta(58, 13)
}
#[test]
fn union_58_13() {
    union(58, 13)
}
#[test]
fn delta_58_14() {
    delta(58, 14)
}
#[test]
fn union_58_14() {
    union(58, 14)
}
#[test]
fn delta_58_15() {
    delta(58, 15)
}
#[test]
fn union_58_15() {
    union(58, 15)
}
#[test]
fn delta_58_16() {
    delta(58, 16)
}
#[test]
fn union_58_16() {
    union(58, 16)
}
#[test]
fn delta_58_17() {
    delta(58, 17)
}
#[test]
fn union_58_17() {
    union(58, 17)
}
#[test]
fn delta_58_18() {
    delta(58, 18)
}
#[test]
fn union_58_18() {
    union(58, 18)
}
#[test]
fn delta_58_19() {
    delta(58, 19)
}
#[test]
fn union_58_19() {
    union(58, 19)
}
#[test]
fn delta_58_20() {
    delta(58, 20)
}
#[test]
fn union_58_20() {
    union(58, 20)
}
#[test]
fn delta_58_21() {
    delta(58, 21)
}
#[test]
fn union_58_21() {
    union(58, 21)
}
#[test]
fn delta_58_22() {
    delta(58, 22)
}
#[test]
fn union_58_22() {
    union(58, 22)
}
#[test]
fn delta_58_23() {
    delta(58, 23)
}
#[test]
fn union_58_23() {
    union(58, 23)
}
#[test]
fn delta_58_24() {
    delta(58, 24)
}
#[test]
fn union_58_24() {
    union(58, 24)
}
#[test]
fn delta_58_25() {
    delta(58, 25)
}
#[test]
fn union_58_25() {
    union(58, 25)
}
#[test]
fn delta_58_26() {
    delta(58, 26)
}
#[test]
fn union_58_26() {
    union(58, 26)
}
#[test]
fn delta_58_27() {
    delta(58, 27)
}
#[test]
fn union_58_27() {
    union(58, 27)
}
#[test]
fn delta_58_28() {
    delta(58, 28)
}
#[test]
fn union_58_28() {
    union(58, 28)
}
#[test]
fn delta_58_29() {
    delta(58, 29)
}
#[test]
fn union_58_29() {
    union(58, 29)
}
#[test]
fn delta_58_30() {
    delta(58, 30)
}
#[test]
fn union_58_30() {
    union(58, 30)
}
#[test]
fn delta_58_31() {
    delta(58, 31)
}
#[test]
fn union_58_31() {
    union(58, 31)
}
#[test]
fn delta_58_32() {
    delta(58, 32)
}
#[test]
fn union_58_32() {
    union(58, 32)
}
#[test]
fn delta_58_33() {
    delta(58, 33)
}
#[test]
fn union_58_33() {
    union(58, 33)
}
#[test]
fn delta_58_34() {
    delta(58, 34)
}
#[test]
fn union_58_34() {
    union(58, 34)
}
#[test]
fn delta_58_35() {
    delta(58, 35)
}
#[test]
fn union_58_35() {
    union(58, 35)
}
#[test]
fn delta_58_36() {
    delta(58, 36)
}
#[test]
fn union_58_36() {
    union(58, 36)
}
#[test]
fn delta_58_37() {
    delta(58, 37)
}
#[test]
fn union_58_37() {
    union(58, 37)
}
#[test]
fn delta_58_38() {
    delta(58, 38)
}
#[test]
fn union_58_38() {
    union(58, 38)
}
#[test]
fn delta_58_39() {
    delta(58, 39)
}
#[test]
fn union_58_39() {
    union(58, 39)
}
#[test]
fn delta_58_40() {
    delta(58, 40)
}
#[test]
fn union_58_40() {
    union(58, 40)
}
#[test]
fn delta_58_41() {
    delta(58, 41)
}
#[test]
fn union_58_41() {
    union(58, 41)
}
#[test]
fn delta_58_42() {
    delta(58, 42)
}
#[test]
fn union_58_42() {
    union(58, 42)
}
#[test]
fn delta_58_43() {
    delta(58, 43)
}
#[test]
fn union_58_43() {
    union(58, 43)
}
#[test]
fn delta_58_44() {
    delta(58, 44)
}
#[test]
fn union_58_44() {
    union(58, 44)
}
#[test]
fn delta_58_45() {
    delta(58, 45)
}
#[test]
fn union_58_45() {
    union(58, 45)
}
#[test]
fn delta_58_46() {
    delta(58, 46)
}
#[test]
fn union_58_46() {
    union(58, 46)
}
#[test]
fn delta_58_47() {
    delta(58, 47)
}
#[test]
fn union_58_47() {
    union(58, 47)
}
#[test]
fn delta_58_48() {
    delta(58, 48)
}
#[test]
fn union_58_48() {
    union(58, 48)
}
#[test]
fn delta_58_49() {
    delta(58, 49)
}
#[test]
fn union_58_49() {
    union(58, 49)
}
#[test]
fn delta_58_50() {
    delta(58, 50)
}
#[test]
fn union_58_50() {
    union(58, 50)
}
#[test]
fn delta_58_51() {
    delta(58, 51)
}
#[test]
fn union_58_51() {
    union(58, 51)
}
#[test]
fn delta_58_52() {
    delta(58, 52)
}
#[test]
fn union_58_52() {
    union(58, 52)
}
#[test]
fn delta_58_53() {
    delta(58, 53)
}
#[test]
fn union_58_53() {
    union(58, 53)
}
#[test]
fn delta_58_54() {
    delta(58, 54)
}
#[test]
fn union_58_54() {
    union(58, 54)
}
#[test]
fn delta_58_55() {
    delta(58, 55)
}
#[test]
fn union_58_55() {
    union(58, 55)
}
#[test]
fn delta_58_56() {
    delta(58, 56)
}
#[test]
fn union_58_56() {
    union(58, 56)
}
#[test]
fn delta_58_57() {
    delta(58, 57)
}
#[test]
fn union_58_57() {
    union(58, 57)
}
#[test]
fn delta_58_58() {
    delta(58, 58)
}
#[test]
fn union_58_58() {
    union(58, 58)
}
#[test]
fn delta_58_59() {
    delta(58, 59)
}
#[test]
fn union_58_59() {
    union(58, 59)
}
#[test]
fn delta_58_60() {
    delta(58, 60)
}
#[test]
fn union_58_60() {
    union(58, 60)
}
#[test]
fn delta_58_61() {
    delta(58, 61)
}
#[test]
fn union_58_61() {
    union(58, 61)
}
#[test]
fn delta_58_62() {
    delta(58, 62)
}
#[test]
fn union_58_62() {
    union(58, 62)
}
#[test]
fn delta_58_63() {
    delta(58, 63)
}
#[test]
fn union_58_63() {
    union(58, 63)
}
#[test]
fn delta_59_00() {
    delta(59, 0)
}
#[test]
fn union_59_00() {
    union(59, 0)
}
#[test]
fn delta_59_01() {
    delta(59, 1)
}
#[test]
fn union_59_01() {
    union(59, 1)
}
#[test]
fn delta_59_02() {
    delta(59, 2)
}
#[test]
fn union_59_02() {
    union(59, 2)
}
#[test]
fn delta_59_03() {
    delta(59, 3)
}
#[test]
fn union_59_03() {
    union(59, 3)
}
#[test]
fn delta_59_04() {
    delta(59, 4)
}
#[test]
fn union_59_04() {
    union(59, 4)
}
#[test]
fn delta_59_05() {
    delta(59, 5)
}
#[test]
fn union_59_05() {
    union(59, 5)
}
#[test]
fn delta_59_06() {
    delta(59, 6)
}
#[test]
fn union_59_06() {
    union(59, 6)
}
#[test]
fn delta_59_07() {
    delta(59, 7)
}
#[test]
fn union_59_07() {
    union(59, 7)
}
#[test]
fn delta_59_08() {
    delta(59, 8)
}
#[test]
fn union_59_08() {
    union(59, 8)
}
#[test]
fn delta_59_09() {
    delta(59, 9)
}
#[test]
fn union_59_09() {
    union(59, 9)
}
#[test]
fn delta_59_10() {
    delta(59, 10)
}
#[test]
fn union_59_10() {
    union(59, 10)
}
#[test]
fn delta_59_11() {
    delta(59, 11)
}
#[test]
fn union_59_11() {
    union(59, 11)
}
#[test]
fn delta_59_12() {
    delta(59, 12)
}
#[test]
fn union_59_12() {
    union(59, 12)
}
#[test]
fn delta_59_13() {
    delta(59, 13)
}
#[test]
fn union_59_13() {
    union(59, 13)
}
#[test]
fn delta_59_14() {
    delta(59, 14)
}
#[test]
fn union_59_14() {
    union(59, 14)
}
#[test]
fn delta_59_15() {
    delta(59, 15)
}
#[test]
fn union_59_15() {
    union(59, 15)
}
#[test]
fn delta_59_16() {
    delta(59, 16)
}
#[test]
fn union_59_16() {
    union(59, 16)
}
#[test]
fn delta_59_17() {
    delta(59, 17)
}
#[test]
fn union_59_17() {
    union(59, 17)
}
#[test]
fn delta_59_18() {
    delta(59, 18)
}
#[test]
fn union_59_18() {
    union(59, 18)
}
#[test]
fn delta_59_19() {
    delta(59, 19)
}
#[test]
fn union_59_19() {
    union(59, 19)
}
#[test]
fn delta_59_20() {
    delta(59, 20)
}
#[test]
fn union_59_20() {
    union(59, 20)
}
#[test]
fn delta_59_21() {
    delta(59, 21)
}
#[test]
fn union_59_21() {
    union(59, 21)
}
#[test]
fn delta_59_22() {
    delta(59, 22)
}
#[test]
fn union_59_22() {
    union(59, 22)
}
#[test]
fn delta_59_23() {
    delta(59, 23)
}
#[test]
fn union_59_23() {
    union(59, 23)
}
#[test]
fn delta_59_24() {
    delta(59, 24)
}
#[test]
fn union_59_24() {
    union(59, 24)
}
#[test]
fn delta_59_25() {
    delta(59, 25)
}
#[test]
fn union_59_25() {
    union(59, 25)
}
#[test]
fn delta_59_26() {
    delta(59, 26)
}
#[test]
fn union_59_26() {
    union(59, 26)
}
#[test]
fn delta_59_27() {
    delta(59, 27)
}
#[test]
fn union_59_27() {
    union(59, 27)
}
#[test]
fn delta_59_28() {
    delta(59, 28)
}
#[test]
fn union_59_28() {
    union(59, 28)
}
#[test]
fn delta_59_29() {
    delta(59, 29)
}
#[test]
fn union_59_29() {
    union(59, 29)
}
#[test]
fn delta_59_30() {
    delta(59, 30)
}
#[test]
fn union_59_30() {
    union(59, 30)
}
#[test]
fn delta_59_31() {
    delta(59, 31)
}
#[test]
fn union_59_31() {
    union(59, 31)
}
#[test]
fn delta_59_32() {
    delta(59, 32)
}
#[test]
fn union_59_32() {
    union(59, 32)
}
#[test]
fn delta_59_33() {
    delta(59, 33)
}
#[test]
fn union_59_33() {
    union(59, 33)
}
#[test]
fn delta_59_34() {
    delta(59, 34)
}
#[test]
fn union_59_34() {
    union(59, 34)
}
#[test]
fn delta_59_35() {
    delta(59, 35)
}
#[test]
fn union_59_35() {
    union(59, 35)
}
#[test]
fn delta_59_36() {
    delta(59, 36)
}
#[test]
fn union_59_36() {
    union(59, 36)
}
#[test]
fn delta_59_37() {
    delta(59, 37)
}
#[test]
fn union_59_37() {
    union(59, 37)
}
#[test]
fn delta_59_38() {
    delta(59, 38)
}
#[test]
fn union_59_38() {
    union(59, 38)
}
#[test]
fn delta_59_39() {
    delta(59, 39)
}
#[test]
fn union_59_39() {
    union(59, 39)
}
#[test]
fn delta_59_40() {
    delta(59, 40)
}
#[test]
fn union_59_40() {
    union(59, 40)
}
#[test]
fn delta_59_41() {
    delta(59, 41)
}
#[test]
fn union_59_41() {
    union(59, 41)
}
#[test]
fn delta_59_42() {
    delta(59, 42)
}
#[test]
fn union_59_42() {
    union(59, 42)
}
#[test]
fn delta_59_43() {
    delta(59, 43)
}
#[test]
fn union_59_43() {
    union(59, 43)
}
#[test]
fn delta_59_44() {
    delta(59, 44)
}
#[test]
fn union_59_44() {
    union(59, 44)
}
#[test]
fn delta_59_45() {
    delta(59, 45)
}
#[test]
fn union_59_45() {
    union(59, 45)
}
#[test]
fn delta_59_46() {
    delta(59, 46)
}
#[test]
fn union_59_46() {
    union(59, 46)
}
#[test]
fn delta_59_47() {
    delta(59, 47)
}
#[test]
fn union_59_47() {
    union(59, 47)
}
#[test]
fn delta_59_48() {
    delta(59, 48)
}
#[test]
fn union_59_48() {
    union(59, 48)
}
#[test]
fn delta_59_49() {
    delta(59, 49)
}
#[test]
fn union_59_49() {
    union(59, 49)
}
#[test]
fn delta_59_50() {
    delta(59, 50)
}
#[test]
fn union_59_50() {
    union(59, 50)
}
#[test]
fn delta_59_51() {
    delta(59, 51)
}
#[test]
fn union_59_51() {
    union(59, 51)
}
#[test]
fn delta_59_52() {
    delta(59, 52)
}
#[test]
fn union_59_52() {
    union(59, 52)
}
#[test]
fn delta_59_53() {
    delta(59, 53)
}
#[test]
fn union_59_53() {
    union(59, 53)
}
#[test]
fn delta_59_54() {
    delta(59, 54)
}
#[test]
fn union_59_54() {
    union(59, 54)
}
#[test]
fn delta_59_55() {
    delta(59, 55)
}
#[test]
fn union_59_55() {
    union(59, 55)
}
#[test]
fn delta_59_56() {
    delta(59, 56)
}
#[test]
fn union_59_56() {
    union(59, 56)
}
#[test]
fn delta_59_57() {
    delta(59, 57)
}
#[test]
fn union_59_57() {
    union(59, 57)
}
#[test]
fn delta_59_58() {
    delta(59, 58)
}
#[test]
fn union_59_58() {
    union(59, 58)
}
#[test]
fn delta_59_59() {
    delta(59, 59)
}
#[test]
fn union_59_59() {
    union(59, 59)
}
#[test]
fn delta_59_60() {
    delta(59, 60)
}
#[test]
fn union_59_60() {
    union(59, 60)
}
#[test]
fn delta_59_61() {
    delta(59, 61)
}
#[test]
fn union_59_61() {
    union(59, 61)
}
#[test]
fn delta_59_62() {
    delta(59, 62)
}
#[test]
fn union_59_62() {
    union(59, 62)
}
#[test]
fn delta_59_63() {
    delta(59, 63)
}
#[test]
fn union_59_63() {
    union(59, 63)
}
#[test]
fn delta_60_00() {
    delta(60, 0)
}
#[test]
fn union_60_00() {
    union(60, 0)
}
#[test]
fn delta_60_01() {
    delta(60, 1)
}
#[test]
fn union_60_01() {
    union(60, 1)
}
#[test]
fn delta_60_02() {
    delta(60, 2)
}
#[test]
fn union_60_02() {
    union(60, 2)
}
#[test]
fn delta_60_03() {
    delta(60, 3)
}
#[test]
fn union_60_03() {
    union(60, 3)
}
#[test]
fn delta_60_04() {
    delta(60, 4)
}
#[test]
fn union_60_04() {
    union(60, 4)
}
#[test]
fn delta_60_05() {
    delta(60, 5)
}
#[test]
fn union_60_05() {
    union(60, 5)
}
#[test]
fn delta_60_06() {
    delta(60, 6)
}
#[test]
fn union_60_06() {
    union(60, 6)
}
#[test]
fn delta_60_07() {
    delta(60, 7)
}
#[test]
fn union_60_07() {
    union(60, 7)
}
#[test]
fn delta_60_08() {
    delta(60, 8)
}
#[test]
fn union_60_08() {
    union(60, 8)
}
#[test]
fn delta_60_09() {
    delta(60, 9)
}
#[test]
fn union_60_09() {
    union(60, 9)
}
#[test]
fn delta_60_10() {
    delta(60, 10)
}
#[test]
fn union_60_10() {
    union(60, 10)
}
#[test]
fn delta_60_11() {
    delta(60, 11)
}
#[test]
fn union_60_11() {
    union(60, 11)
}
#[test]
fn delta_60_12() {
    delta(60, 12)
}
#[test]
fn union_60_12() {
    union(60, 12)
}
#[test]
fn delta_60_13() {
    delta(60, 13)
}
#[test]
fn union_60_13() {
    union(60, 13)
}
#[test]
fn delta_60_14() {
    delta(60, 14)
}
#[test]
fn union_60_14() {
    union(60, 14)
}
#[test]
fn delta_60_15() {
    delta(60, 15)
}
#[test]
fn union_60_15() {
    union(60, 15)
}
#[test]
fn delta_60_16() {
    delta(60, 16)
}
#[test]
fn union_60_16() {
    union(60, 16)
}
#[test]
fn delta_60_17() {
    delta(60, 17)
}
#[test]
fn union_60_17() {
    union(60, 17)
}
#[test]
fn delta_60_18() {
    delta(60, 18)
}
#[test]
fn union_60_18() {
    union(60, 18)
}
#[test]
fn delta_60_19() {
    delta(60, 19)
}
#[test]
fn union_60_19() {
    union(60, 19)
}
#[test]
fn delta_60_20() {
    delta(60, 20)
}
#[test]
fn union_60_20() {
    union(60, 20)
}
#[test]
fn delta_60_21() {
    delta(60, 21)
}
#[test]
fn union_60_21() {
    union(60, 21)
}
#[test]
fn delta_60_22() {
    delta(60, 22)
}
#[test]
fn union_60_22() {
    union(60, 22)
}
#[test]
fn delta_60_23() {
    delta(60, 23)
}
#[test]
fn union_60_23() {
    union(60, 23)
}
#[test]
fn delta_60_24() {
    delta(60, 24)
}
#[test]
fn union_60_24() {
    union(60, 24)
}
#[test]
fn delta_60_25() {
    delta(60, 25)
}
#[test]
fn union_60_25() {
    union(60, 25)
}
#[test]
fn delta_60_26() {
    delta(60, 26)
}
#[test]
fn union_60_26() {
    union(60, 26)
}
#[test]
fn delta_60_27() {
    delta(60, 27)
}
#[test]
fn union_60_27() {
    union(60, 27)
}
#[test]
fn delta_60_28() {
    delta(60, 28)
}
#[test]
fn union_60_28() {
    union(60, 28)
}
#[test]
fn delta_60_29() {
    delta(60, 29)
}
#[test]
fn union_60_29() {
    union(60, 29)
}
#[test]
fn delta_60_30() {
    delta(60, 30)
}
#[test]
fn union_60_30() {
    union(60, 30)
}
#[test]
fn delta_60_31() {
    delta(60, 31)
}
#[test]
fn union_60_31() {
    union(60, 31)
}
#[test]
fn delta_60_32() {
    delta(60, 32)
}
#[test]
fn union_60_32() {
    union(60, 32)
}
#[test]
fn delta_60_33() {
    delta(60, 33)
}
#[test]
fn union_60_33() {
    union(60, 33)
}
#[test]
fn delta_60_34() {
    delta(60, 34)
}
#[test]
fn union_60_34() {
    union(60, 34)
}
#[test]
fn delta_60_35() {
    delta(60, 35)
}
#[test]
fn union_60_35() {
    union(60, 35)
}
#[test]
fn delta_60_36() {
    delta(60, 36)
}
#[test]
fn union_60_36() {
    union(60, 36)
}
#[test]
fn delta_60_37() {
    delta(60, 37)
}
#[test]
fn union_60_37() {
    union(60, 37)
}
#[test]
fn delta_60_38() {
    delta(60, 38)
}
#[test]
fn union_60_38() {
    union(60, 38)
}
#[test]
fn delta_60_39() {
    delta(60, 39)
}
#[test]
fn union_60_39() {
    union(60, 39)
}
#[test]
fn delta_60_40() {
    delta(60, 40)
}
#[test]
fn union_60_40() {
    union(60, 40)
}
#[test]
fn delta_60_41() {
    delta(60, 41)
}
#[test]
fn union_60_41() {
    union(60, 41)
}
#[test]
fn delta_60_42() {
    delta(60, 42)
}
#[test]
fn union_60_42() {
    union(60, 42)
}
#[test]
fn delta_60_43() {
    delta(60, 43)
}
#[test]
fn union_60_43() {
    union(60, 43)
}
#[test]
fn delta_60_44() {
    delta(60, 44)
}
#[test]
fn union_60_44() {
    union(60, 44)
}
#[test]
fn delta_60_45() {
    delta(60, 45)
}
#[test]
fn union_60_45() {
    union(60, 45)
}
#[test]
fn delta_60_46() {
    delta(60, 46)
}
#[test]
fn union_60_46() {
    union(60, 46)
}
#[test]
fn delta_60_47() {
    delta(60, 47)
}
#[test]
fn union_60_47() {
    union(60, 47)
}
#[test]
fn delta_60_48() {
    delta(60, 48)
}
#[test]
fn union_60_48() {
    union(60, 48)
}
#[test]
fn delta_60_49() {
    delta(60, 49)
}
#[test]
fn union_60_49() {
    union(60, 49)
}
#[test]
fn delta_60_50() {
    delta(60, 50)
}
#[test]
fn union_60_50() {
    union(60, 50)
}
#[test]
fn delta_60_51() {
    delta(60, 51)
}
#[test]
fn union_60_51() {
    union(60, 51)
}
#[test]
fn delta_60_52() {
    delta(60, 52)
}
#[test]
fn union_60_52() {
    union(60, 52)
}
#[test]
fn delta_60_53() {
    delta(60, 53)
}
#[test]
fn union_60_53() {
    union(60, 53)
}
#[test]
fn delta_60_54() {
    delta(60, 54)
}
#[test]
fn union_60_54() {
    union(60, 54)
}
#[test]
fn delta_60_55() {
    delta(60, 55)
}
#[test]
fn union_60_55() {
    union(60, 55)
}
#[test]
fn delta_60_56() {
    delta(60, 56)
}
#[test]
fn union_60_56() {
    union(60, 56)
}
#[test]
fn delta_60_57() {
    delta(60, 57)
}
#[test]
fn union_60_57() {
    union(60, 57)
}
#[test]
fn delta_60_58() {
    delta(60, 58)
}
#[test]
fn union_60_58() {
    union(60, 58)
}
#[test]
fn delta_60_59() {
    delta(60, 59)
}
#[test]
fn union_60_59() {
    union(60, 59)
}
#[test]
fn delta_60_60() {
    delta(60, 60)
}
#[test]
fn union_60_60() {
    union(60, 60)
}
#[test]
fn delta_60_61() {
    delta(60, 61)
}
#[test]
fn union_60_61() {
    union(60, 61)
}
#[test]
fn delta_60_62() {
    delta(60, 62)
}
#[test]
fn union_60_62() {
    union(60, 62)
}
#[test]
fn delta_60_63() {
    delta(60, 63)
}
#[test]
fn union_60_63() {
    union(60, 63)
}
#[test]
fn delta_61_00() {
    delta(61, 0)
}
#[test]
fn union_61_00() {
    union(61, 0)
}
#[test]
fn delta_61_01() {
    delta(61, 1)
}
#[test]
fn union_61_01() {
    union(61, 1)
}
#[test]
fn delta_61_02() {
    delta(61, 2)
}
#[test]
fn union_61_02() {
    union(61, 2)
}
#[test]
fn delta_61_03() {
    delta(61, 3)
}
#[test]
fn union_61_03() {
    union(61, 3)
}
#[test]
fn delta_61_04() {
    delta(61, 4)
}
#[test]
fn union_61_04() {
    union(61, 4)
}
#[test]
fn delta_61_05() {
    delta(61, 5)
}
#[test]
fn union_61_05() {
    union(61, 5)
}
#[test]
fn delta_61_06() {
    delta(61, 6)
}
#[test]
fn union_61_06() {
    union(61, 6)
}
#[test]
fn delta_61_07() {
    delta(61, 7)
}
#[test]
fn union_61_07() {
    union(61, 7)
}
#[test]
fn delta_61_08() {
    delta(61, 8)
}
#[test]
fn union_61_08() {
    union(61, 8)
}
#[test]
fn delta_61_09() {
    delta(61, 9)
}
#[test]
fn union_61_09() {
    union(61, 9)
}
#[test]
fn delta_61_10() {
    delta(61, 10)
}
#[test]
fn union_61_10() {
    union(61, 10)
}
#[test]
fn delta_61_11() {
    delta(61, 11)
}
#[test]
fn union_61_11() {
    union(61, 11)
}
#[test]
fn delta_61_12() {
    delta(61, 12)
}
#[test]
fn union_61_12() {
    union(61, 12)
}
#[test]
fn delta_61_13() {
    delta(61, 13)
}
#[test]
fn union_61_13() {
    union(61, 13)
}
#[test]
fn delta_61_14() {
    delta(61, 14)
}
#[test]
fn union_61_14() {
    union(61, 14)
}
#[test]
fn delta_61_15() {
    delta(61, 15)
}
#[test]
fn union_61_15() {
    union(61, 15)
}
#[test]
fn delta_61_16() {
    delta(61, 16)
}
#[test]
fn union_61_16() {
    union(61, 16)
}
#[test]
fn delta_61_17() {
    delta(61, 17)
}
#[test]
fn union_61_17() {
    union(61, 17)
}
#[test]
fn delta_61_18() {
    delta(61, 18)
}
#[test]
fn union_61_18() {
    union(61, 18)
}
#[test]
fn delta_61_19() {
    delta(61, 19)
}
#[test]
fn union_61_19() {
    union(61, 19)
}
#[test]
fn delta_61_20() {
    delta(61, 20)
}
#[test]
fn union_61_20() {
    union(61, 20)
}
#[test]
fn delta_61_21() {
    delta(61, 21)
}
#[test]
fn union_61_21() {
    union(61, 21)
}
#[test]
fn delta_61_22() {
    delta(61, 22)
}
#[test]
fn union_61_22() {
    union(61, 22)
}
#[test]
fn delta_61_23() {
    delta(61, 23)
}
#[test]
fn union_61_23() {
    union(61, 23)
}
#[test]
fn delta_61_24() {
    delta(61, 24)
}
#[test]
fn union_61_24() {
    union(61, 24)
}
#[test]
fn delta_61_25() {
    delta(61, 25)
}
#[test]
fn union_61_25() {
    union(61, 25)
}
#[test]
fn delta_61_26() {
    delta(61, 26)
}
#[test]
fn union_61_26() {
    union(61, 26)
}
#[test]
fn delta_61_27() {
    delta(61, 27)
}
#[test]
fn union_61_27() {
    union(61, 27)
}
#[test]
fn delta_61_28() {
    delta(61, 28)
}
#[test]
fn union_61_28() {
    union(61, 28)
}
#[test]
fn delta_61_29() {
    delta(61, 29)
}
#[test]
fn union_61_29() {
    union(61, 29)
}
#[test]
fn delta_61_30() {
    delta(61, 30)
}
#[test]
fn union_61_30() {
    union(61, 30)
}
#[test]
fn delta_61_31() {
    delta(61, 31)
}
#[test]
fn union_61_31() {
    union(61, 31)
}
#[test]
fn delta_61_32() {
    delta(61, 32)
}
#[test]
fn union_61_32() {
    union(61, 32)
}
#[test]
fn delta_61_33() {
    delta(61, 33)
}
#[test]
fn union_61_33() {
    union(61, 33)
}
#[test]
fn delta_61_34() {
    delta(61, 34)
}
#[test]
fn union_61_34() {
    union(61, 34)
}
#[test]
fn delta_61_35() {
    delta(61, 35)
}
#[test]
fn union_61_35() {
    union(61, 35)
}
#[test]
fn delta_61_36() {
    delta(61, 36)
}
#[test]
fn union_61_36() {
    union(61, 36)
}
#[test]
fn delta_61_37() {
    delta(61, 37)
}
#[test]
fn union_61_37() {
    union(61, 37)
}
#[test]
fn delta_61_38() {
    delta(61, 38)
}
#[test]
fn union_61_38() {
    union(61, 38)
}
#[test]
fn delta_61_39() {
    delta(61, 39)
}
#[test]
fn union_61_39() {
    union(61, 39)
}
#[test]
fn delta_61_40() {
    delta(61, 40)
}
#[test]
fn union_61_40() {
    union(61, 40)
}
#[test]
fn delta_61_41() {
    delta(61, 41)
}
#[test]
fn union_61_41() {
    union(61, 41)
}
#[test]
fn delta_61_42() {
    delta(61, 42)
}
#[test]
fn union_61_42() {
    union(61, 42)
}
#[test]
fn delta_61_43() {
    delta(61, 43)
}
#[test]
fn union_61_43() {
    union(61, 43)
}
#[test]
fn delta_61_44() {
    delta(61, 44)
}
#[test]
fn union_61_44() {
    union(61, 44)
}
#[test]
fn delta_61_45() {
    delta(61, 45)
}
#[test]
fn union_61_45() {
    union(61, 45)
}
#[test]
fn delta_61_46() {
    delta(61, 46)
}
#[test]
fn union_61_46() {
    union(61, 46)
}
#[test]
fn delta_61_47() {
    delta(61, 47)
}
#[test]
fn union_61_47() {
    union(61, 47)
}
#[test]
fn delta_61_48() {
    delta(61, 48)
}
#[test]
fn union_61_48() {
    union(61, 48)
}
#[test]
fn delta_61_49() {
    delta(61, 49)
}
#[test]
fn union_61_49() {
    union(61, 49)
}
#[test]
fn delta_61_50() {
    delta(61, 50)
}
#[test]
fn union_61_50() {
    union(61, 50)
}
#[test]
fn delta_61_51() {
    delta(61, 51)
}
#[test]
fn union_61_51() {
    union(61, 51)
}
#[test]
fn delta_61_52() {
    delta(61, 52)
}
#[test]
fn union_61_52() {
    union(61, 52)
}
#[test]
fn delta_61_53() {
    delta(61, 53)
}
#[test]
fn union_61_53() {
    union(61, 53)
}
#[test]
fn delta_61_54() {
    delta(61, 54)
}
#[test]
fn union_61_54() {
    union(61, 54)
}
#[test]
fn delta_61_55() {
    delta(61, 55)
}
#[test]
fn union_61_55() {
    union(61, 55)
}
#[test]
fn delta_61_56() {
    delta(61, 56)
}
#[test]
fn union_61_56() {
    union(61, 56)
}
#[test]
fn delta_61_57() {
    delta(61, 57)
}
#[test]
fn union_61_57() {
    union(61, 57)
}
#[test]
fn delta_61_58() {
    delta(61, 58)
}
#[test]
fn union_61_58() {
    union(61, 58)
}
#[test]
fn delta_61_59() {
    delta(61, 59)
}
#[test]
fn union_61_59() {
    union(61, 59)
}
#[test]
fn delta_61_60() {
    delta(61, 60)
}
#[test]
fn union_61_60() {
    union(61, 60)
}
#[test]
fn delta_61_61() {
    delta(61, 61)
}
#[test]
fn union_61_61() {
    union(61, 61)
}
#[test]
fn delta_61_62() {
    delta(61, 62)
}
#[test]
fn union_61_62() {
    union(61, 62)
}
#[test]
fn delta_61_63() {
    delta(61, 63)
}
#[test]
fn union_61_63() {
    union(61, 63)
}
#[test]
fn delta_62_00() {
    delta(62, 0)
}
#[test]
fn union_62_00() {
    union(62, 0)
}
#[test]
fn delta_62_01() {
    delta(62, 1)
}
#[test]
fn union_62_01() {
    union(62, 1)
}
#[test]
fn delta_62_02() {
    delta(62, 2)
}
#[test]
fn union_62_02() {
    union(62, 2)
}
#[test]
fn delta_62_03() {
    delta(62, 3)
}
#[test]
fn union_62_03() {
    union(62, 3)
}
#[test]
fn delta_62_04() {
    delta(62, 4)
}
#[test]
fn union_62_04() {
    union(62, 4)
}
#[test]
fn delta_62_05() {
    delta(62, 5)
}
#[test]
fn union_62_05() {
    union(62, 5)
}
#[test]
fn delta_62_06() {
    delta(62, 6)
}
#[test]
fn union_62_06() {
    union(62, 6)
}
#[test]
fn delta_62_07() {
    delta(62, 7)
}
#[test]
fn union_62_07() {
    union(62, 7)
}
#[test]
fn delta_62_08() {
    delta(62, 8)
}
#[test]
fn union_62_08() {
    union(62, 8)
}
#[test]
fn delta_62_09() {
    delta(62, 9)
}
#[test]
fn union_62_09() {
    union(62, 9)
}
#[test]
fn delta_62_10() {
    delta(62, 10)
}
#[test]
fn union_62_10() {
    union(62, 10)
}
#[test]
fn delta_62_11() {
    delta(62, 11)
}
#[test]
fn union_62_11() {
    union(62, 11)
}
#[test]
fn delta_62_12() {
    delta(62, 12)
}
#[test]
fn union_62_12() {
    union(62, 12)
}
#[test]
fn delta_62_13() {
    delta(62, 13)
}
#[test]
fn union_62_13() {
    union(62, 13)
}
#[test]
fn delta_62_14() {
    delta(62, 14)
}
#[test]
fn union_62_14() {
    union(62, 14)
}
#[test]
fn delta_62_15() {
    delta(62, 15)
}
#[test]
fn union_62_15() {
    union(62, 15)
}
#[test]
fn delta_62_16() {
    delta(62, 16)
}
#[test]
fn union_62_16() {
    union(62, 16)
}
#[test]
fn delta_62_17() {
    delta(62, 17)
}
#[test]
fn union_62_17() {
    union(62, 17)
}
#[test]
fn delta_62_18() {
    delta(62, 18)
}
#[test]
fn union_62_18() {
    union(62, 18)
}
#[test]
fn delta_62_19() {
    delta(62, 19)
}
#[test]
fn union_62_19() {
    union(62, 19)
}
#[test]
fn delta_62_20() {
    delta(62, 20)
}
#[test]
fn union_62_20() {
    union(62, 20)
}
#[test]
fn delta_62_21() {
    delta(62, 21)
}
#[test]
fn union_62_21() {
    union(62, 21)
}
#[test]
fn delta_62_22() {
    delta(62, 22)
}
#[test]
fn union_62_22() {
    union(62, 22)
}
#[test]
fn delta_62_23() {
    delta(62, 23)
}
#[test]
fn union_62_23() {
    union(62, 23)
}
#[test]
fn delta_62_24() {
    delta(62, 24)
}
#[test]
fn union_62_24() {
    union(62, 24)
}
#[test]
fn delta_62_25() {
    delta(62, 25)
}
#[test]
fn union_62_25() {
    union(62, 25)
}
#[test]
fn delta_62_26() {
    delta(62, 26)
}
#[test]
fn union_62_26() {
    union(62, 26)
}
#[test]
fn delta_62_27() {
    delta(62, 27)
}
#[test]
fn union_62_27() {
    union(62, 27)
}
#[test]
fn delta_62_28() {
    delta(62, 28)
}
#[test]
fn union_62_28() {
    union(62, 28)
}
#[test]
fn delta_62_29() {
    delta(62, 29)
}
#[test]
fn union_62_29() {
    union(62, 29)
}
#[test]
fn delta_62_30() {
    delta(62, 30)
}
#[test]
fn union_62_30() {
    union(62, 30)
}
#[test]
fn delta_62_31() {
    delta(62, 31)
}
#[test]
fn union_62_31() {
    union(62, 31)
}
#[test]
fn delta_62_32() {
    delta(62, 32)
}
#[test]
fn union_62_32() {
    union(62, 32)
}
#[test]
fn delta_62_33() {
    delta(62, 33)
}
#[test]
fn union_62_33() {
    union(62, 33)
}
#[test]
fn delta_62_34() {
    delta(62, 34)
}
#[test]
fn union_62_34() {
    union(62, 34)
}
#[test]
fn delta_62_35() {
    delta(62, 35)
}
#[test]
fn union_62_35() {
    union(62, 35)
}
#[test]
fn delta_62_36() {
    delta(62, 36)
}
#[test]
fn union_62_36() {
    union(62, 36)
}
#[test]
fn delta_62_37() {
    delta(62, 37)
}
#[test]
fn union_62_37() {
    union(62, 37)
}
#[test]
fn delta_62_38() {
    delta(62, 38)
}
#[test]
fn union_62_38() {
    union(62, 38)
}
#[test]
fn delta_62_39() {
    delta(62, 39)
}
#[test]
fn union_62_39() {
    union(62, 39)
}
#[test]
fn delta_62_40() {
    delta(62, 40)
}
#[test]
fn union_62_40() {
    union(62, 40)
}
#[test]
fn delta_62_41() {
    delta(62, 41)
}
#[test]
fn union_62_41() {
    union(62, 41)
}
#[test]
fn delta_62_42() {
    delta(62, 42)
}
#[test]
fn union_62_42() {
    union(62, 42)
}
#[test]
fn delta_62_43() {
    delta(62, 43)
}
#[test]
fn union_62_43() {
    union(62, 43)
}
#[test]
fn delta_62_44() {
    delta(62, 44)
}
#[test]
fn union_62_44() {
    union(62, 44)
}
#[test]
fn delta_62_45() {
    delta(62, 45)
}
#[test]
fn union_62_45() {
    union(62, 45)
}
#[test]
fn delta_62_46() {
    delta(62, 46)
}
#[test]
fn union_62_46() {
    union(62, 46)
}
#[test]
fn delta_62_47() {
    delta(62, 47)
}
#[test]
fn union_62_47() {
    union(62, 47)
}
#[test]
fn delta_62_48() {
    delta(62, 48)
}
#[test]
fn union_62_48() {
    union(62, 48)
}
#[test]
fn delta_62_49() {
    delta(62, 49)
}
#[test]
fn union_62_49() {
    union(62, 49)
}
#[test]
fn delta_62_50() {
    delta(62, 50)
}
#[test]
fn union_62_50() {
    union(62, 50)
}
#[test]
fn delta_62_51() {
    delta(62, 51)
}
#[test]
fn union_62_51() {
    union(62, 51)
}
#[test]
fn delta_62_52() {
    delta(62, 52)
}
#[test]
fn union_62_52() {
    union(62, 52)
}
#[test]
fn delta_62_53() {
    delta(62, 53)
}
#[test]
fn union_62_53() {
    union(62, 53)
}
#[test]
fn delta_62_54() {
    delta(62, 54)
}
#[test]
fn union_62_54() {
    union(62, 54)
}
#[test]
fn delta_62_55() {
    delta(62, 55)
}
#[test]
fn union_62_55() {
    union(62, 55)
}
#[test]
fn delta_62_56() {
    delta(62, 56)
}
#[test]
fn union_62_56() {
    union(62, 56)
}
#[test]
fn delta_62_57() {
    delta(62, 57)
}
#[test]
fn union_62_57() {
    union(62, 57)
}
#[test]
fn delta_62_58() {
    delta(62, 58)
}
#[test]
fn union_62_58() {
    union(62, 58)
}
#[test]
fn delta_62_59() {
    delta(62, 59)
}
#[test]
fn union_62_59() {
    union(62, 59)
}
#[test]
fn delta_62_60() {
    delta(62, 60)
}
#[test]
fn union_62_60() {
    union(62, 60)
}
#[test]
fn delta_62_61() {
    delta(62, 61)
}
#[test]
fn union_62_61() {
    union(62, 61)
}
#[test]
fn delta_62_62() {
    delta(62, 62)
}
#[test]
fn union_62_62() {
    union(62, 62)
}
#[test]
fn delta_62_63() {
    delta(62, 63)
}
#[test]
fn union_62_63() {
    union(62, 63)
}
#[test]
fn delta_63_00() {
    delta(63, 0)
}
#[test]
fn union_63_00() {
    union(63, 0)
}
#[test]
fn delta_63_01() {
    delta(63, 1)
}
#[test]
fn union_63_01() {
    union(63, 1)
}
#[test]
fn delta_63_02() {
    delta(63, 2)
}
#[test]
fn union_63_02() {
    union(63, 2)
}
#[test]
fn delta_63_03() {
    delta(63, 3)
}
#[test]
fn union_63_03() {
    union(63, 3)
}
#[test]
fn delta_63_04() {
    delta(63, 4)
}
#[test]
fn union_63_04() {
    union(63, 4)
}
#[test]
fn delta_63_05() {
    delta(63, 5)
}
#[test]
fn union_63_05() {
    union(63, 5)
}
#[test]
fn delta_63_06() {
    delta(63, 6)
}
#[test]
fn union_63_06() {
    union(63, 6)
}
#[test]
fn delta_63_07() {
    delta(63, 7)
}
#[test]
fn union_63_07() {
    union(63, 7)
}
#[test]
fn delta_63_08() {
    delta(63, 8)
}
#[test]
fn union_63_08() {
    union(63, 8)
}
#[test]
fn delta_63_09() {
    delta(63, 9)
}
#[test]
fn union_63_09() {
    union(63, 9)
}
#[test]
fn delta_63_10() {
    delta(63, 10)
}
#[test]
fn union_63_10() {
    union(63, 10)
}
#[test]
fn delta_63_11() {
    delta(63, 11)
}
#[test]
fn union_63_11() {
    union(63, 11)
}
#[test]
fn delta_63_12() {
    delta(63, 12)
}
#[test]
fn union_63_12() {
    union(63, 12)
}
#[test]
fn delta_63_13() {
    delta(63, 13)
}
#[test]
fn union_63_13() {
    union(63, 13)
}
#[test]
fn delta_63_14() {
    delta(63, 14)
}
#[test]
fn union_63_14() {
    union(63, 14)
}
#[test]
fn delta_63_15() {
    delta(63, 15)
}
#[test]
fn union_63_15() {
    union(63, 15)
}
#[test]
fn delta_63_16() {
    delta(63, 16)
}
#[test]
fn union_63_16() {
    union(63, 16)
}
#[test]
fn delta_63_17() {
    delta(63, 17)
}
#[test]
fn union_63_17() {
    union(63, 17)
}
#[test]
fn delta_63_18() {
    delta(63, 18)
}
#[test]
fn union_63_18() {
    union(63, 18)
}
#[test]
fn delta_63_19() {
    delta(63, 19)
}
#[test]
fn union_63_19() {
    union(63, 19)
}
#[test]
fn delta_63_20() {
    delta(63, 20)
}
#[test]
fn union_63_20() {
    union(63, 20)
}
#[test]
fn delta_63_21() {
    delta(63, 21)
}
#[test]
fn union_63_21() {
    union(63, 21)
}
#[test]
fn delta_63_22() {
    delta(63, 22)
}
#[test]
fn union_63_22() {
    union(63, 22)
}
#[test]
fn delta_63_23() {
    delta(63, 23)
}
#[test]
fn union_63_23() {
    union(63, 23)
}
#[test]
fn delta_63_24() {
    delta(63, 24)
}
#[test]
fn union_63_24() {
    union(63, 24)
}
#[test]
fn delta_63_25() {
    delta(63, 25)
}
#[test]
fn union_63_25() {
    union(63, 25)
}
#[test]
fn delta_63_26() {
    delta(63, 26)
}
#[test]
fn union_63_26() {
    union(63, 26)
}
#[test]
fn delta_63_27() {
    delta(63, 27)
}
#[test]
fn union_63_27() {
    union(63, 27)
}
#[test]
fn delta_63_28() {
    delta(63, 28)
}
#[test]
fn union_63_28() {
    union(63, 28)
}
#[test]
fn delta_63_29() {
    delta(63, 29)
}
#[test]
fn union_63_29() {
    union(63, 29)
}
#[test]
fn delta_63_30() {
    delta(63, 30)
}
#[test]
fn union_63_30() {
    union(63, 30)
}
#[test]
fn delta_63_31() {
    delta(63, 31)
}
#[test]
fn union_63_31() {
    union(63, 31)
}
#[test]
fn delta_63_32() {
    delta(63, 32)
}
#[test]
fn union_63_32() {
    union(63, 32)
}
#[test]
fn delta_63_33() {
    delta(63, 33)
}
#[test]
fn union_63_33() {
    union(63, 33)
}
#[test]
fn delta_63_34() {
    delta(63, 34)
}
#[test]
fn union_63_34() {
    union(63, 34)
}
#[test]
fn delta_63_35() {
    delta(63, 35)
}
#[test]
fn union_63_35() {
    union(63, 35)
}
#[test]
fn delta_63_36() {
    delta(63, 36)
}
#[test]
fn union_63_36() {
    union(63, 36)
}
#[test]
fn delta_63_37() {
    delta(63, 37)
}
#[test]
fn union_63_37() {
    union(63, 37)
}
#[test]
fn delta_63_38() {
    delta(63, 38)
}
#[test]
fn union_63_38() {
    union(63, 38)
}
#[test]
fn delta_63_39() {
    delta(63, 39)
}
#[test]
fn union_63_39() {
    union(63, 39)
}
#[test]
fn delta_63_40() {
    delta(63, 40)
}
#[test]
fn union_63_40() {
    union(63, 40)
}
#[test]
fn delta_63_41() {
    delta(63, 41)
}
#[test]
fn union_63_41() {
    union(63, 41)
}
#[test]
fn delta_63_42() {
    delta(63, 42)
}
#[test]
fn union_63_42() {
    union(63, 42)
}
#[test]
fn delta_63_43() {
    delta(63, 43)
}
#[test]
fn union_63_43() {
    union(63, 43)
}
#[test]
fn delta_63_44() {
    delta(63, 44)
}
#[test]
fn union_63_44() {
    union(63, 44)
}
#[test]
fn delta_63_45() {
    delta(63, 45)
}
#[test]
fn union_63_45() {
    union(63, 45)
}
#[test]
fn delta_63_46() {
    delta(63, 46)
}
#[test]
fn union_63_46() {
    union(63, 46)
}
#[test]
fn delta_63_47() {
    delta(63, 47)
}
#[test]
fn union_63_47() {
    union(63, 47)
}
#[test]
fn delta_63_48() {
    delta(63, 48)
}
#[test]
fn union_63_48() {
    union(63, 48)
}
#[test]
fn delta_63_49() {
    delta(63, 49)
}
#[test]
fn union_63_49() {
    union(63, 49)
}
#[test]
fn delta_63_50() {
    delta(63, 50)
}
#[test]
fn union_63_50() {
    union(63, 50)
}
#[test]
fn delta_63_51() {
    delta(63, 51)
}
#[test]
fn union_63_51() {
    union(63, 51)
}
#[test]
fn delta_63_52() {
    delta(63, 52)
}
#[test]
fn union_63_52() {
    union(63, 52)
}
#[test]
fn delta_63_53() {
    delta(63, 53)
}
#[test]
fn union_63_53() {
    union(63, 53)
}
#[test]
fn delta_63_54() {
    delta(63, 54)
}
#[test]
fn union_63_54() {
    union(63, 54)
}
#[test]
fn delta_63_55() {
    delta(63, 55)
}
#[test]
fn union_63_55() {
    union(63, 55)
}
#[test]
fn delta_63_56() {
    delta(63, 56)
}
#[test]
fn union_63_56() {
    union(63, 56)
}
#[test]
fn delta_63_57() {
    delta(63, 57)
}
#[test]
fn union_63_57() {
    union(63, 57)
}
#[test]
fn delta_63_58() {
    delta(63, 58)
}
#[test]
fn union_63_58() {
    union(63, 58)
}
#[test]
fn delta_63_59() {
    delta(63, 59)
}
#[test]
fn union_63_59() {
    union(63, 59)
}
#[test]
fn delta_63_60() {
    delta(63, 60)
}
#[test]
fn union_63_60() {
    union(63, 60)
}
#[test]
fn delta_63_61() {
    delta(63, 61)
}
#[test]
fn union_63_61() {
    union(63, 61)
}
#[test]
fn delta_63_62() {
    delta(63, 62)
}
#[test]
fn union_63_62() {
    union(63, 62)
}
#[test]
fn delta_63_63() {
    delta(63, 63)
}
#[test]
fn union_63_63() {
    union(63, 63)
}
