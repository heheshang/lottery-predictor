use crate::models::{LotteryDraw, PredictionResult, AnalysisResult, LotteryType};
use rand::seq::SliceRandom;
use rand::Rng;
use std::collections::HashMap;
use std::marker::PhantomData;

pub trait LotteryConfig {
    fn red_ball_count() -> usize;
    fn blue_ball_count() -> usize;
    fn red_ball_range() -> (u8, u8);
    fn blue_ball_range() -> (u8, u8);
    fn lottery_type() -> LotteryType;
}

pub struct LotteryPredictor<T: LotteryConfig> {
    _config: PhantomData<T>,
}

impl<T: LotteryConfig> LotteryPredictor<T> {
    pub fn new() -> Self {
        LotteryPredictor { _config: PhantomData }
    }

    pub fn predict_next_draw(&self, data: &[LotteryDraw], algorithm: &str) -> PredictionResult {
        match algorithm {
            "frequency" => self.frequency_based_prediction(data),
            "hot_cold" => self.hot_cold_based_prediction(data),
            "statistical" => self.statistical_prediction(data),
            "machine_learning" => self.ml_based_prediction(data),
            _ => self.frequency_based_prediction(data),
        }
    }

    pub fn analyze_data(&self, data: &[LotteryDraw]) -> AnalysisResult {
        let red_frequency = self.calculate_red_frequency(data);
        let blue_frequency = self.calculate_blue_frequency(data);

        let mut hot_red: Vec<(u8, f64)> = red_frequency
            .iter()
            .map(|(&ball, &count)| (ball, count as f64 / data.len() as f64))
            .collect();

        let mut hot_blue: Vec<(u8, f64)> = blue_frequency
            .iter()
            .map(|(&ball, &count)| (ball, count as f64 / data.len() as f64))
            .collect();

        hot_red.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        hot_blue.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

        let cold_red: Vec<(u8, f64)> = hot_red.iter().rev().take(10).cloned().collect();
        let cold_blue: Vec<(u8, f64)> = hot_blue.iter().rev().take(10).cloned().collect();

        let hot_red = hot_red.into_iter().take(10).collect();
        let hot_blue = hot_blue.into_iter().take(10).collect();

        let red_frequency_distribution: Vec<(u8, usize)> = red_frequency.into_iter().collect();
        let blue_frequency_distribution: Vec<(u8, usize)> = blue_frequency.into_iter().collect();

        AnalysisResult {
            hot_red_numbers: hot_red,
            cold_red_numbers: cold_red,
            hot_blue_numbers: hot_blue,
            cold_blue_numbers: cold_blue,
            red_frequency_distribution,
            blue_frequency_distribution,
            lottery_type: T::lottery_type(),
        }
    }

    fn frequency_based_prediction(&self, data: &[LotteryDraw]) -> PredictionResult {
        let red_frequency = self.calculate_red_frequency(data);
        let blue_frequency = self.calculate_blue_frequency(data);

        let (red_min, red_max) = T::red_ball_range();
        let (blue_min, blue_max) = T::blue_ball_range();

        let mut red_balls: Vec<u8> = (red_min..=red_max).collect();
        let mut blue_balls: Vec<u8> = (blue_min..=blue_max).collect();

        red_balls.sort_by(|&a, &b| {
            let freq_a = red_frequency.get(&a).unwrap_or(&0);
            let freq_b = red_frequency.get(&b).unwrap_or(&0);
            freq_b.cmp(freq_a)
        });

        blue_balls.sort_by(|&a, &b| {
            let freq_a = blue_frequency.get(&a).unwrap_or(&0);
            let freq_b = blue_frequency.get(&b).unwrap_or(&0);
            freq_b.cmp(freq_a)
        });

        let predicted_red: Vec<u8> = red_balls.into_iter().take(T::red_ball_count()).collect();
        let predicted_blue: Vec<u8> = blue_balls.into_iter().take(T::blue_ball_count()).collect();

        PredictionResult {
            predicted_red_balls: predicted_red,
            predicted_blue_balls: predicted_blue,
            confidence: 0.75,
            algorithm_used: "frequency_based".to_string(),
            lottery_type: T::lottery_type(),
        }
    }

    fn hot_cold_based_prediction(&self, data: &[LotteryDraw]) -> PredictionResult {
        let analysis = self.analyze_data(data);
        let mut rng = rand::thread_rng();
        let mut predicted_red = Vec::new();
        let mut predicted_blue = Vec::new();

        let (red_min, red_max) = T::red_ball_range();
        let (blue_min, blue_max) = T::blue_ball_range();

        for _ in 0..T::red_ball_count() {
            if rng.gen_bool(0.7) {
                if let Some((hot_num, _)) = analysis.hot_red_numbers.choose(&mut rng) {
                    if !predicted_red.contains(hot_num) {
                        predicted_red.push(*hot_num);
                        continue;
                    }
                }
            }
            let available: Vec<u8> = (red_min..=red_max)
                .filter(|&n| !predicted_red.contains(&n))
                .collect();
            if let Some(&chosen) = available.choose(&mut rng) {
                predicted_red.push(chosen);
            }
        }
        predicted_red.sort();

        for _ in 0..T::blue_ball_count() {
            if rng.gen_bool(0.7) {
                if let Some((hot_num, _)) = analysis.hot_blue_numbers.choose(&mut rng) {
                    if !predicted_blue.contains(hot_num) {
                        predicted_blue.push(*hot_num);
                        continue;
                    }
                }
            }
            let available: Vec<u8> = (blue_min..=blue_max)
                .filter(|&n| !predicted_blue.contains(&n))
                .collect();
            if let Some(&chosen) = available.choose(&mut rng) {
                predicted_blue.push(chosen);
            }
        }
        predicted_blue.sort();

        PredictionResult {
            predicted_red_balls: predicted_red,
            predicted_blue_balls: predicted_blue,
            confidence: 0.68,
            algorithm_used: "hot_cold_based".to_string(),
            lottery_type: T::lottery_type(),
        }
    }

    fn statistical_prediction(&self, data: &[LotteryDraw]) -> PredictionResult {
        let red_frequency = self.calculate_red_frequency(data);
        let blue_frequency = self.calculate_blue_frequency(data);

        let (red_min, red_max) = T::red_ball_range();
        let (blue_min, blue_max) = T::blue_ball_range();

        let mut red_balls: Vec<u8> = (red_min..=red_max).collect();
        let mut blue_balls: Vec<u8> = (blue_min..=blue_max).collect();

        red_balls.sort_by(|&a, &b| {
            let freq_a = red_frequency.get(&a).unwrap_or(&0);
            let freq_b = red_frequency.get(&b).unwrap_or(&0);
            freq_b.cmp(freq_a)
        });

        blue_balls.sort_by(|&a, &b| {
            let freq_a = blue_frequency.get(&a).unwrap_or(&0);
            let freq_b = blue_frequency.get(&b).unwrap_or(&0);
            freq_b.cmp(freq_a)
        });

        let predicted_red: Vec<u8> = red_balls.into_iter().take(T::red_ball_count()).collect();
        let predicted_blue: Vec<u8> = blue_balls.into_iter().take(T::blue_ball_count()).collect();

        PredictionResult {
            predicted_red_balls: predicted_red,
            predicted_blue_balls: predicted_blue,
            confidence: 0.72,
            algorithm_used: "statistical".to_string(),
            lottery_type: T::lottery_type(),
        }
    }

    fn ml_based_prediction(&self, data: &[LotteryDraw]) -> PredictionResult {
        let frequency_pred = self.frequency_based_prediction(data);
        let statistical_pred = self.statistical_prediction(data);
        let hot_cold_pred = self.hot_cold_based_prediction(data);

        let mut all_red: Vec<u8> = Vec::new();
        let mut all_blue: Vec<u8> = Vec::new();

        all_red.extend(frequency_pred.predicted_red_balls);
        all_red.extend(statistical_pred.predicted_red_balls);
        all_red.extend(hot_cold_pred.predicted_red_balls);

        all_blue.extend(frequency_pred.predicted_blue_balls);
        all_blue.extend(statistical_pred.predicted_blue_balls);
        all_blue.extend(hot_cold_pred.predicted_blue_balls);

        let mut red_counts = HashMap::new();
        for &red in &all_red {
            *red_counts.entry(red).or_insert(0) += 1;
        }

        let mut blue_counts = HashMap::new();
        for &blue in &all_blue {
            *blue_counts.entry(blue).or_insert(0) += 1;
        }

        let mut sorted_red: Vec<(u8, i32)> = red_counts.into_iter().collect();
        sorted_red.sort_by(|a, b| b.1.cmp(&a.1));

        let mut sorted_blue: Vec<(u8, i32)> = blue_counts.into_iter().collect();
        sorted_blue.sort_by(|a, b| b.1.cmp(&a.1));

        let predicted_red: Vec<u8> = sorted_red
            .into_iter()
            .map(|(ball, _)| ball)
            .take(T::red_ball_count())
            .collect();
        let predicted_blue: Vec<u8> = sorted_blue
            .into_iter()
            .map(|(ball, _)| ball)
            .take(T::blue_ball_count())
            .collect();

        PredictionResult {
            predicted_red_balls: predicted_red,
            predicted_blue_balls: predicted_blue,
            confidence: 0.8,
            algorithm_used: "machine_learning".to_string(),
            lottery_type: T::lottery_type(),
        }
    }

    pub fn calculate_red_frequency(&self, data: &[LotteryDraw]) -> HashMap<u8, usize> {
        let mut frequency = HashMap::new();
        for draw in data {
            for &ball in &draw.red_balls {
                *frequency.entry(ball).or_insert(0) += 1;
            }
        }
        frequency
    }

    pub fn calculate_blue_frequency(&self, data: &[LotteryDraw]) -> HashMap<u8, usize> {
        let mut frequency = HashMap::new();
        for draw in data {
            for &ball in &draw.blue_balls {
                *frequency.entry(ball).or_insert(0) += 1;
            }
        }
        frequency
    }
}
