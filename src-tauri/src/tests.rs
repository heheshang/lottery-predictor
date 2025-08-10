#[cfg(test)]
mod tests {
    use crate::daletou_config::DaletouConfig;
    use crate::models::{LotteryDraw, LotteryType};
    use crate::predictor::LotteryPredictor;
    use crate::shuangseqiu_config::ShuangseqiuConfig;

    type ShuangseqiuPredictor = LotteryPredictor<ShuangseqiuConfig>;
    type DaletouPredictor = LotteryPredictor<DaletouConfig>;

    fn create_shuangseqiu_test_data() -> Vec<LotteryDraw> {
        vec![
            LotteryDraw {
                date: "2024-01-01".to_string(),
                red_balls: vec![1, 2, 3, 4, 5, 6],
                blue_balls: vec![7],
                issue: "2024001".to_string(),
                lottery_type: LotteryType::Shuangseqiu,
            },
            LotteryDraw {
                date: "2024-01-02".to_string(),
                red_balls: vec![7, 8, 9, 10, 11, 12],
                blue_balls: vec![14],
                issue: "2024002".to_string(),
                lottery_type: LotteryType::Shuangseqiu,
            },
            LotteryDraw {
                date: "2024-01-03".to_string(),
                red_balls: vec![1, 8, 15, 16, 17, 18],
                blue_balls: vec![9],
                issue: "2024003".to_string(),
                lottery_type: LotteryType::Shuangseqiu,
            },
            LotteryDraw {
                date: "2024-01-04".to_string(),
                red_balls: vec![2, 9, 19, 20, 21, 22],
                blue_balls: vec![10],
                issue: "2024004".to_string(),
                lottery_type: LotteryType::Shuangseqiu,
            },
            LotteryDraw {
                date: "2024-01-05".to_string(),
                red_balls: vec![3, 10, 23, 24, 25, 26],
                blue_balls: vec![11],
                issue: "2024005".to_string(),
                lottery_type: LotteryType::Shuangseqiu,
            },
        ]
    }

    fn create_daletou_test_data() -> Vec<LotteryDraw> {
        vec![
            LotteryDraw {
                date: "2024-01-01".to_string(),
                red_balls: vec![1, 2, 3, 4, 5],
                blue_balls: vec![6, 7],
                issue: "2024001".to_string(),
                lottery_type: LotteryType::Daletou,
            },
            LotteryDraw {
                date: "2024-01-02".to_string(),
                red_balls: vec![8, 9, 10, 11, 12],
                blue_balls: vec![1, 2],
                issue: "2024002".to_string(),
                lottery_type: LotteryType::Daletou,
            },
            LotteryDraw {
                date: "2024-01-03".to_string(),
                red_balls: vec![1, 8, 15, 16, 17],
                blue_balls: vec![8, 9],
                issue: "2024003".to_string(),
                lottery_type: LotteryType::Daletou,
            },
        ]
    }

    #[test]
    fn test_calculate_red_frequency_shuangseqiu() {
        let data = create_shuangseqiu_test_data();
        let predictor = ShuangseqiuPredictor::new();
        let frequency = predictor.calculate_red_frequency(&data);

        assert_eq!(frequency.get(&1), Some(&2));
        assert_eq!(frequency.get(&2), Some(&2));
        assert_eq!(frequency.get(&3), Some(&2));
        assert_eq!(frequency.get(&4), Some(&1));
        assert_eq!(frequency.get(&100), None);
    }

    #[test]
    fn test_calculate_blue_frequency_shuangseqiu() {
        let data = create_shuangseqiu_test_data();
        let predictor = ShuangseqiuPredictor::new();
        let frequency = predictor.calculate_blue_frequency(&data);

        assert_eq!(frequency.get(&7), Some(&1));
        assert_eq!(frequency.get(&14), Some(&1));
        assert_eq!(frequency.get(&9), Some(&1));
        assert_eq!(frequency.get(&100), None);
    }

    #[test]
    fn test_frequency_based_prediction_shuangseqiu() {
        let data = create_shuangseqiu_test_data();
        let predictor = ShuangseqiuPredictor::new();
        let result = predictor.predict_next_draw(&data, "frequency");

        assert_eq!(result.predicted_red_balls.len(), 6);
        assert_eq!(result.predicted_blue_balls.len(), 1);
        assert!(result.predicted_blue_balls[0] >= 1 && result.predicted_blue_balls[0] <= 16);
        assert_eq!(result.algorithm_used, "frequency_based");
        assert!(result.confidence >= 0.0 && result.confidence <= 1.0);

        let mut sorted_red = result.predicted_red_balls.clone();
        sorted_red.sort();
        let mut deduped = sorted_red.clone();
        deduped.dedup();
        assert_eq!(sorted_red.len(), deduped.len());
    }

    #[test]
    fn test_hot_cold_based_prediction_shuangseqiu() {
        let data = create_shuangseqiu_test_data();
        let predictor = ShuangseqiuPredictor::new();
        let result = predictor.predict_next_draw(&data, "hot_cold");

        assert_eq!(result.predicted_red_balls.len(), 6);
        assert_eq!(result.predicted_blue_balls.len(), 1);
        assert!(result.predicted_blue_balls[0] >= 1 && result.predicted_blue_balls[0] <= 16);
        assert_eq!(result.algorithm_used, "hot_cold_based");
        assert!(result.confidence >= 0.0 && result.confidence <= 1.0);

        let sorted_red = result.predicted_red_balls.clone();
        assert_eq!(sorted_red, result.predicted_red_balls);
    }

    #[test]
    fn test_analyze_data_shuangseqiu() {
        let data = create_shuangseqiu_test_data();
        let predictor = ShuangseqiuPredictor::new();
        let analysis = predictor.analyze_data(&data);

        assert!(!analysis.hot_red_numbers.is_empty());
        assert!(!analysis.cold_red_numbers.is_empty());
        assert!(!analysis.red_frequency_distribution.is_empty());
    }

    #[test]
    fn test_frequency_based_prediction_daletou() {
        let data = create_daletou_test_data();
        let predictor = DaletouPredictor::new();
        let result = predictor.predict_next_draw(&data, "frequency");

        assert_eq!(result.predicted_red_balls.len(), 5);
        assert_eq!(result.predicted_blue_balls.len(), 2);
        assert!(result.predicted_blue_balls.iter().all(|&b| b >= 1 && b <= 12));
        assert_eq!(result.algorithm_used, "frequency_based");
    }

    #[test]
    fn test_hot_cold_based_prediction_daletou() {
        let data = create_daletou_test_data();
        let predictor = DaletouPredictor::new();
        let result = predictor.predict_next_draw(&data, "hot_cold");

        assert_eq!(result.predicted_red_balls.len(), 5);
        assert_eq!(result.predicted_blue_balls.len(), 2);
        assert!(result.predicted_blue_balls.iter().all(|&b| b >= 1 && b <= 12));
        assert_eq!(result.algorithm_used, "hot_cold_based");
    }

    #[test]
    fn test_analyze_data_daletou() {
        let data = create_daletou_test_data();
        let predictor = DaletouPredictor::new();
        let analysis = predictor.analyze_data(&data);

        assert!(!analysis.hot_red_numbers.is_empty());
        assert!(!analysis.cold_red_numbers.is_empty());
        assert!(!analysis.red_frequency_distribution.is_empty());
    }
}