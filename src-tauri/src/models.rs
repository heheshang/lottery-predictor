use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize,PartialEq, Eq)]
pub enum LotteryType {
    Shuangseqiu, // 双色球 6红(1-33) + 1蓝(1-16)
    Daletou,     // 大乐透 5红(1-35) + 2蓝(1-12)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LotteryDraw {
    pub date: String,
    pub red_balls: Vec<u8>,
    pub blue_balls: Vec<u8>, // 改为复数以支持大乐透的2个蓝球
    pub issue: String,
    pub lottery_type: LotteryType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LotteryData {
    pub draws: Vec<LotteryDraw>,
    pub lottery_type: LotteryType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PredictionResult {
    pub predicted_red_balls: Vec<u8>,
    pub predicted_blue_balls: Vec<u8>, // 改为复数
    pub confidence: f64,
    pub algorithm_used: String,
    pub lottery_type: LotteryType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisResult {
    pub hot_red_numbers: Vec<(u8, f64)>,
    pub cold_red_numbers: Vec<(u8, f64)>,
    pub hot_blue_numbers: Vec<(u8, f64)>,
    pub cold_blue_numbers: Vec<(u8, f64)>,
    pub red_frequency_distribution: Vec<(u8, usize)>,
    pub blue_frequency_distribution: Vec<(u8, usize)>,
    pub lottery_type: LotteryType,
}