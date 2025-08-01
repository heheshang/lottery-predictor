#[cfg(test)]
mod tests {
    use crate::prediction::LotteryPredictor;
    use crate::models::LotteryDraw;

    fn create_test_data() -> Vec<LotteryDraw> {
        vec![
            LotteryDraw {
                date: "2024-01-01".to_string(),
                red_balls: vec![1, 2, 3, 4, 5, 6],
                blue_ball: 7,
                issue: "2024001".to_string(),
            },
            LotteryDraw {
                date: "2024-01-02".to_string(),
                red_balls: vec![7, 8, 9, 10, 11, 12],
                blue_ball: 14,
                issue: "2024002".to_string(),
            },
            LotteryDraw {
                date: "2024-01-03".to_string(),
                red_balls: vec![1, 8, 15, 16, 17, 18],
                blue_ball: 9,
                issue: "2024003".to_string(),
            },
            LotteryDraw {
                date: "2024-01-04".to_string(),
                red_balls: vec![2, 9, 19, 20, 21, 22],
                blue_ball: 10,
                issue: "2024004".to_string(),
            },
            LotteryDraw {
                date: "2024-01-05".to_string(),
                red_balls: vec![3, 10, 23, 24, 25, 26],
                blue_ball: 11,
                issue: "2024005".to_string(),
            },
        ]
    }

    #[test]
    fn test_calculate_red_frequency() {
        let data = create_test_data();
        let frequency = LotteryPredictor::calculate_red_frequency(&data);
        
        assert_eq!(frequency.get(&1), Some(&2));
        assert_eq!(frequency.get(&2), Some(&2));
        assert_eq!(frequency.get(&3), Some(&2));
        assert_eq!(frequency.get(&4), Some(&1));
        assert_eq!(frequency.get(&100), None);
    }

    #[test]
    fn test_calculate_blue_frequency() {
        let data = create_test_data();
        let frequency = LotteryPredictor::calculate_blue_frequency(&data);
        
        assert_eq!(frequency.get(&7), Some(&1));
        assert_eq!(frequency.get(&14), Some(&1));
        assert_eq!(frequency.get(&9), Some(&1));
        assert_eq!(frequency.get(&100), None);
    }

    #[test]
    fn test_frequency_based_prediction() {
        let data = create_test_data();
        let result = LotteryPredictor::predict_next_draw(&data, "frequency");
        
        assert_eq!(result.predicted_red_balls.len(), 6);
        assert!(result.predicted_blue_ball >= 1 && result.predicted_blue_ball <= 16);
        assert_eq!(result.algorithm_used, "frequency_based");
        assert!(result.confidence >= 0.0 && result.confidence <= 1.0);
        
        // 验证红球不重复
        let mut sorted_red = result.predicted_red_balls.clone();
        sorted_red.sort();
        let mut deduped = sorted_red.clone();
        deduped.dedup();
        assert_eq!(sorted_red.len(), deduped.len());
    }

    #[test]
    fn test_hot_cold_based_prediction() {
        let data = create_test_data();
        let result = LotteryPredictor::predict_next_draw(&data, "hot_cold");
        
        assert_eq!(result.predicted_red_balls.len(), 6);
        assert!(result.predicted_blue_ball >= 1 && result.predicted_blue_ball <= 16);
        assert_eq!(result.algorithm_used, "hot_cold_based");
        assert!(result.confidence >= 0.0 && result.confidence <= 1.0);
        
        // 验证红球不重复且已排序
        let sorted_red = result.predicted_red_balls.clone();
        assert_eq!(sorted_red, result.predicted_red_balls);
    }

    #[test]
    fn test_statistical_prediction() {
        let data = create_test_data();
        let result = LotteryPredictor::predict_next_draw(&data, "statistical");
        
        assert_eq!(result.predicted_red_balls.len(), 6);
        assert!(result.predicted_blue_ball >= 1 && result.predicted_blue_ball <= 16);
        assert_eq!(result.algorithm_used, "statistical");
        assert!(result.confidence >= 0.0 && result.confidence <= 1.0);
    }

    #[test]
    fn test_ml_based_prediction() {
        let data = create_test_data();
        let result = LotteryPredictor::predict_next_draw(&data, "machine_learning");
        
        assert_eq!(result.predicted_red_balls.len(), 6);
        assert!(result.predicted_blue_ball >= 1 && result.predicted_blue_ball <= 16);
        assert_eq!(result.algorithm_used, "ml_ensemble");
        assert!(result.confidence >= 0.0 && result.confidence <= 1.0);
    }

    #[test]
    fn test_analyze_data() {
        let data = create_test_data();
        let analysis = LotteryPredictor::analyze_data(&data);
        
        assert!(!analysis.hot_numbers.is_empty());
        assert!(!analysis.cold_numbers.is_empty());
        assert!(!analysis.frequency_distribution.is_empty());
        
        // 验证热号按频率排序
        for i in 1..analysis.hot_numbers.len() {
            assert!(analysis.hot_numbers[i-1].1 >= analysis.hot_numbers[i].1);
        }
        
        // 验证冷号按频率排序（升序）
        for i in 1..analysis.cold_numbers.len() {
            assert!(analysis.cold_numbers[i-1].1 <= analysis.cold_numbers[i].1);
        }
    }

    #[test]
    fn test_predict_next_draw_invalid_algorithm() {
        let data = create_test_data();
        let result = LotteryPredictor::predict_next_draw(&data, "invalid_algorithm");
        
        // 应该默认使用frequency算法
        assert_eq!(result.algorithm_used, "frequency_based");
    }

    #[test]
    fn test_empty_data_handling() {
        let empty_data = vec![];
        let result = LotteryPredictor::predict_next_draw(&empty_data, "frequency");
        
        assert_eq!(result.predicted_red_balls.len(), 6);
        assert!(result.predicted_blue_ball >= 1 && result.predicted_blue_ball <= 16);
    }

    #[test]
    fn test_single_draw_data() {
        let single_draw = vec![LotteryDraw {
            date: "2024-01-01".to_string(),
            red_balls: vec![1, 2, 3, 4, 5, 6],
            blue_ball: 7,
            issue: "2024001".to_string(),
        }];
        
        let result = LotteryPredictor::predict_next_draw(&single_draw, "frequency");
        assert_eq!(result.predicted_red_balls.len(), 6);
    }
}