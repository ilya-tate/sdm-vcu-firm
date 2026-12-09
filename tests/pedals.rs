use sdm_vcu_firm::pedals::{APPS1, APPS2, BRAKE, torque};

#[embedded_test::tests]
mod percent {
    use super::*;
    use defmt::assert_eq;

    #[test]
    fn rejects_out_of_range() {
        for raw in [4101, u16::MAX] {
            assert_eq!(APPS1.percent(raw), None);
        }
    }

    #[test]
    fn accepts_range_limits() {
        assert_eq!(APPS1.percent(0), Some(0));
        assert_eq!(APPS1.percent(4100), Some(100));
    }

    #[test]
    fn reads_zero_in_deadband() {
        for raw in [0, 1, 9, 10] {
            assert_eq!(APPS1.percent(raw), Some(0));
        }
    }

    #[test]
    fn rounds_down() {
        assert_eq!(APPS1.percent(49), Some(0));
        assert_eq!(APPS1.percent(50), Some(1));
        assert_eq!(APPS1.percent(2004), Some(49));
        assert_eq!(APPS1.percent(2005), Some(50));
        assert_eq!(APPS2.percent(2005), Some(50));
        assert_eq!(BRAKE.percent(2005), Some(50));
        assert_eq!(APPS1.percent(3999), Some(99));
    }

    #[test]
    fn caps_at_full() {
        for raw in [4000, 4001, 4095, 4100] {
            assert_eq!(APPS1.percent(raw), Some(100));
        }
    }

    #[test]
    fn never_decreases() {
        let mut last = 0;
        for raw in 0..=4100 {
            let percent = APPS1.percent(raw).unwrap();
            assert!(percent >= last && percent <= 100);
            last = percent;
        }
    }
}

#[embedded_test::tests]
mod torque {
    use super::*;
    use defmt::assert_eq;

    #[test]
    fn scales_percent() {
        assert_eq!(torque(0), 0);
        assert_eq!(torque(1), 10);
        assert_eq!(torque(50), 500);
        assert_eq!(torque(99), 990);
        assert_eq!(torque(100), 1000);
    }

    #[test]
    fn stays_in_limit_for_every_input() {
        for raw in 0..=u16::MAX {
            assert!(APPS1.percent(raw).map_or(0, torque) <= 1000);
        }
    }
}
