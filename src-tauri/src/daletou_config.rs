use crate::models::LotteryType;
use crate::predictor::LotteryConfig;

pub struct DaletouConfig;

impl LotteryConfig for DaletouConfig {
    fn red_ball_count() -> usize {
        5
    }

    fn blue_ball_count() -> usize {
        2
    }

    fn red_ball_range() -> (u8, u8) {
        (1, 35)
    }

    fn blue_ball_range() -> (u8, u8) {
        (1, 12)
    }

    fn lottery_type() -> LotteryType {
        LotteryType::Daletou
    }
}