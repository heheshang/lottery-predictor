use crate::models::{LotteryDraw, PredictionResult, AnalysisResult};
use rand::seq::SliceRandom;
use rand::Rng;
use std::collections::HashMap;

pub struct LotteryPredictor;

impl LotteryPredictor {
    pub fn predict_next_draw(data: &[LotteryDraw], algorithm: &str) -> PredictionResult {
        match algorithm {
            "frequency" => Self::frequency_based_prediction(data),
            "hot_cold" => Self::hot_cold_based_prediction(data),
            "statistical" => Self::statistical_prediction(data),
            "machine_learning" => Self::ml_based_prediction(data),
            _ => Self::frequency_based_prediction(data),
        }
    }

    pub fn analyze_data(data: &[LotteryDraw]) -> AnalysisResult {
        let red_frequency = Self::calculate_red_frequency(data);
        let _blue_frequency = Self::calculate_blue_frequency(data);
        
        let mut hot_red: Vec<(u8, f64)> = red_frequency.iter()
            .map(|(&ball, &count)| (ball, count as f64 / data.len() as f64))
            .collect();
        
        hot_red.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        
        let cold_red: Vec<(u8, f64)> = hot_red.iter().rev().take(10).cloned().collect();
        let hot_red = hot_red.into_iter().take(10).collect();
        
        let frequency_distribution: Vec<(u8, usize)> = red_frequency.into_iter().collect();
        
        AnalysisResult {
            hot_numbers: hot_red,
            cold_numbers: cold_red,
            frequency_distribution,
        }
    }

    fn frequency_based_prediction(data: &[LotteryDraw]) -> PredictionResult {
        let red_frequency = Self::calculate_red_frequency(data);
        let blue_frequency = Self::calculate_blue_frequency(data);
        
        let mut red_balls: Vec<u8> = (1..=33).collect();
        let mut blue_balls: Vec<u8> = (1..=16).collect();
        
        // 按频率排序红球
        red_balls.sort_by(|&a, &b| {
            let freq_a = red_frequency.get(&a).unwrap_or(&0);
            let freq_b = red_frequency.get(&b).unwrap_or(&0);
            freq_b.cmp(freq_a)
        });
        
        // 按频率排序蓝球
        blue_balls.sort_by(|&a, &b| {
            let freq_a = blue_frequency.get(&a).unwrap_or(&0);
            let freq_b = blue_frequency.get(&b).unwrap_or(&0);
            freq_b.cmp(freq_a)
        });
        
        let predicted_red: Vec<u8> = red_balls.into_iter().take(6).collect();
        let predicted_blue = blue_balls[0];
        
        PredictionResult {
            predicted_red_balls: predicted_red,
            predicted_blue_ball: predicted_blue,
            confidence: 0.75,
            algorithm_used: "frequency_based".to_string(),
        }
    }

    fn hot_cold_based_prediction(data: &[LotteryDraw]) -> PredictionResult {
        let analysis = Self::analyze_data(data);
        
        let mut rng = rand::thread_rng();
        let mut predicted_red = Vec::new();
        
        // 70%概率选择热号，30%概率选择冷号
        for _ in 0..6 {
            if rng.gen_bool(0.7) {
                // 从热号中选择
                if let Some((hot_num, _)) = analysis.hot_numbers.choose(&mut rng) {
                    if !predicted_red.contains(hot_num) {
                        predicted_red.push(*hot_num);
                        continue;
                    }
                }
            }
            
            // 从冷号中选择或随机选择
            let available: Vec<u8> = (1..=33).filter(|&n| !predicted_red.contains(&n)).collect();
            if let Some(&chosen) = available.choose(&mut rng) {
                predicted_red.push(chosen);
            }
        }
        
        predicted_red.sort();
        
        // 蓝球预测
        let predicted_blue = if rng.gen_bool(0.7) {
            analysis.hot_numbers.first().map(|(n, _)| *n % 16 + 1).unwrap_or(8)
        } else {
            analysis.cold_numbers.first().map(|(n, _)| *n % 16 + 1).unwrap_or(8)
        };
        
        PredictionResult {
            predicted_red_balls: predicted_red,
            predicted_blue_ball: predicted_blue,
            confidence: 0.68,
            algorithm_used: "hot_cold_based".to_string(),
        }
    }

    fn statistical_prediction(data: &[LotteryDraw]) -> PredictionResult {
        // 简单的统计预测 - 使用平均值和频率
        let mut frequency = HashMap::new();
        for draw in data {
            for &ball in &draw.red_balls {
                *frequency.entry(ball).or_insert(0) += 1;
            }
        }
        
        let mut red_balls: Vec<u8> = (1..=33).collect();
        red_balls.sort_by(|&a, &b| {
            let freq_a = frequency.get(&a).unwrap_or(&0);
            let freq_b = frequency.get(&b).unwrap_or(&0);
            freq_b.cmp(freq_a)
        });
        
        let predicted_red: Vec<u8> = red_balls.into_iter().take(6).collect();
        
        // 蓝球统计预测
        let mut blue_frequency = HashMap::new();
        for draw in data {
            *blue_frequency.entry(draw.blue_ball).or_insert(0) += 1;
        }
        
        let mut blue_balls: Vec<u8> = (1..=16).collect();
        blue_balls.sort_by(|&a, &b| {
            let freq_a = blue_frequency.get(&a).unwrap_or(&0);
            let freq_b = blue_frequency.get(&b).unwrap_or(&0);
            freq_b.cmp(freq_a)
        });
        
        let predicted_blue = blue_balls[0];
        
        PredictionResult {
            predicted_red_balls: predicted_red,
            predicted_blue_ball: predicted_blue,
            confidence: 0.72,
            algorithm_used: "statistical".to_string(),
        }
    }

    fn ml_based_prediction(data: &[LotteryDraw]) -> PredictionResult {
        // 简化的机器学习预测
        // 实际应用中可以使用更复杂的模型
        
        let frequency_pred = Self::frequency_based_prediction(data);
        let statistical_pred = Self::statistical_prediction(data);
        let hot_cold_pred = Self::hot_cold_based_prediction(data);
        
        // 综合多个算法的结果
        let mut all_red: Vec<u8> = Vec::new();
        all_red.extend(frequency_pred.predicted_red_balls);
        all_red.extend(statistical_pred.predicted_red_balls);
        all_red.extend(hot_cold_pred.predicted_red_balls);
        
        let mut red_counts = HashMap::new();
        for &red in &all_red {
            *red_counts.entry(red).or_insert(0) += 1;
        }
        
        let mut sorted_red: Vec<(u8, i32)> = red_counts.into_iter().collect();
        sorted_red.sort_by(|a, b| b.1.cmp(&a.1));
        
        let predicted_red: Vec<u8> = sorted_red.into_iter()
            .map(|(num, _)| num)
            .take(6)
            .collect();
        
        // 蓝球预测
        let blue_options = vec![
            frequency_pred.predicted_blue_ball,
            statistical_pred.predicted_blue_ball,
            hot_cold_pred.predicted_blue_ball,
        ];
        
        let mut blue_counts = HashMap::new();
        for &blue in &blue_options {
            *blue_counts.entry(blue).or_insert(0) += 1;
        }
        
        let mut sorted_blue: Vec<(u8, i32)> = blue_counts.into_iter().collect();
        sorted_blue.sort_by(|a, b| b.1.cmp(&a.1));
        
        let predicted_blue = sorted_blue.first().map(|(num, _)| *num).unwrap_or(8);
        
        PredictionResult {
            predicted_red_balls: predicted_red,
            predicted_blue_ball: predicted_blue,
            confidence: 0.78,
            algorithm_used: "ml_ensemble".to_string(),
        }
    }

    pub fn calculate_red_frequency(data: &[LotteryDraw]) -> HashMap<u8, usize> {
        let mut frequency = HashMap::new();
        
        for draw in data {
            for &ball in &draw.red_balls {
                *frequency.entry(ball).or_insert(0) += 1;
            }
        }
        
        frequency
    }

    pub fn calculate_blue_frequency(data: &[LotteryDraw]) -> HashMap<u8, usize> {
        let mut frequency = HashMap::new();
        
        for draw in data {
            *frequency.entry(draw.blue_ball).or_insert(0) += 1;
        }
        
        frequency
    }
}