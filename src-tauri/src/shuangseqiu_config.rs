use crate::models::LotteryType;
use crate::predictor::{LotteryConfig};

pub struct ShuangseqiuConfig;

impl LotteryConfig for ShuangseqiuConfig {
    fn red_ball_count() -> usize {
        6
    }

    fn blue_ball_count() -> usize {
        1
    }

    fn red_ball_range() -> (u8, u8) {
        (1, 33)
    }

    fn blue_ball_range() -> (u8, u8) {
        (1, 16)
    }

    fn lottery_type() -> LotteryType {
        LotteryType::Shuangseqiu
    }
}