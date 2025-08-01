mod models;
mod lottery_api;
mod prediction;
#[cfg(test)]
mod tests;

use models::{PredictionResult, AnalysisResult, LotteryData};
use lottery_api::LotteryAPI;
use prediction::LotteryPredictor;

#[tauri::command]
async fn fetch_latest_lottery_data() -> Result<LotteryData, String> {
    match LotteryAPI::fetch_latest_data().await {
        Ok(draws) => Ok(LotteryData { draws }),
        Err(e) => {
            eprintln!("Error fetching data: {}", e);
            // 返回模拟数据作为后备
            Ok(LotteryData {
                draws: vec![
                    crate::models::LotteryDraw {
                        date: "2024-01-01".to_string(),
                        red_balls: vec![1, 8, 12, 19, 25, 33],
                        blue_ball: 16,
                        issue: "2024001".to_string(),
                    },
                    crate::models::LotteryDraw {
                        date: "2024-01-03".to_string(),
                        red_balls: vec![3, 9, 15, 21, 27, 30],
                        blue_ball: 8,
                        issue: "2024002".to_string(),
                    },
                    crate::models::LotteryDraw {
                        date: "2024-01-05".to_string(),
                        red_balls: vec![5, 11, 14, 20, 26, 32],
                        blue_ball: 12,
                        issue: "2024003".to_string(),
                    },
                ],
            })
        }
    }
}

#[tauri::command]
async fn fetch_historical_lottery_data(count: usize) -> Result<LotteryData, String> {
    match LotteryAPI::fetch_historical_data(count).await {
        Ok(draws) => Ok(LotteryData { draws }),
        Err(e) => {
            eprintln!("Error fetching historical data: {}", e);
            // 返回模拟数据
            let demo_data = vec![
                crate::models::LotteryDraw {
                    date: "2024-01-01".to_string(),
                    red_balls: vec![1, 8, 12, 19, 25, 33],
                    blue_ball: 16,
                    issue: "2024001".to_string(),
                },
                crate::models::LotteryDraw {
                    date: "2024-01-03".to_string(),
                    red_balls: vec![3, 9, 15, 21, 27, 30],
                    blue_ball: 8,
                    issue: "2024002".to_string(),
                },
                crate::models::LotteryDraw {
                    date: "2024-01-05".to_string(),
                    red_balls: vec![5, 11, 14, 20, 26, 32],
                    blue_ball: 12,
                    issue: "2024003".to_string(),
                },
            ];
            let truncated = demo_data.into_iter().take(count).collect();
            Ok(LotteryData { draws: truncated })
        }
    }
}

#[tauri::command]
async fn predict_lottery(data: LotteryData, algorithm: String) -> Result<PredictionResult, String> {
    let prediction = LotteryPredictor::predict_next_draw(&data.draws,&algorithm
    );
    Ok(prediction)
}

#[tauri::command]
async fn analyze_lottery_data(data: LotteryData) -> Result<AnalysisResult, String> {
    let analysis = LotteryPredictor::analyze_data(&data.draws);
    Ok(analysis)
}

#[tauri::command]
fn get_available_algorithms() -> Vec<String> {
    vec![
        "frequency".to_string(),
        "hot_cold".to_string(),
        "statistical".to_string(),
        "machine_learning".to_string(),
    ]
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_http::init())
        .invoke_handler(tauri::generate_handler![
            fetch_latest_lottery_data,
            fetch_historical_lottery_data,
            predict_lottery,
            analyze_lottery_data,
            get_available_algorithms
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
