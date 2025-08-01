use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LotteryDraw {
    pub date: String,
    pub red_balls: Vec<u8>,
    pub blue_ball: u8,
    pub issue: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LotteryData {
    pub draws: Vec<LotteryDraw>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PredictionResult {
    pub predicted_red_balls: Vec<u8>,
    pub predicted_blue_ball: u8,
    pub confidence: f64,
    pub algorithm_used: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisResult {
    pub hot_numbers: Vec<(u8, f64)>,
    pub cold_numbers: Vec<(u8, f64)>,
    pub frequency_distribution: Vec<(u8, usize)>,
}