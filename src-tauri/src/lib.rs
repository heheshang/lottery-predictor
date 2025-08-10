mod daletou_api;
mod daletou_config;
mod lottery_api;
mod models;
mod predictor;
mod shuangseqiu_config;

#[cfg(test)]
mod tests;

use daletou_api::DaletouAPI;
use daletou_config::DaletouConfig;
use lottery_api::ShuangseqiuAPI;
use models::{AnalysisResult, LotteryData, LotteryDraw, LotteryType, PredictionResult};
use predictor::LotteryPredictor;
use shuangseqiu_config::ShuangseqiuConfig;

type ShuangseqiuPredictor = LotteryPredictor<ShuangseqiuConfig>;
type DaletouPredictor = LotteryPredictor<DaletouConfig>;


#[tauri::command]
async fn fetch_latest_lottery_data(lottery_type: LotteryType) -> Result<LotteryData, String> {
    let draws = match lottery_type {
        LotteryType::Shuangseqiu => ShuangseqiuAPI::fetch_latest_data().await,
        LotteryType::Daletou => DaletouAPI::fetch_latest_data().await,
    };

    match draws {
        Ok(draws) => Ok(LotteryData { draws, lottery_type }),
        Err(e) => {
            eprintln!("Error fetching data: {}", e);
            // 返回模拟数据作为后备
            let demo_draws = if lottery_type == LotteryType::Shuangseqiu {
                ShuangseqiuAPI::get_demo_data()
            } else {
                DaletouAPI::get_demo_data()
            };
            Ok(LotteryData { draws: demo_draws, lottery_type })
        }
    }
}

#[tauri::command]
async fn fetch_historical_lottery_data(lottery_type: LotteryType, count: usize) -> Result<LotteryData, String> {
    let draws = match lottery_type {
        LotteryType::Shuangseqiu => ShuangseqiuAPI::fetch_historical_data(count).await,
        LotteryType::Daletou => DaletouAPI::fetch_historical_data(count).await,
    };

    match draws {
        Ok(draws) => Ok(LotteryData { draws, lottery_type }),
        Err(e) => {
            eprintln!("Error fetching historical data: {}", e);
            // 返回模拟数据
            let demo_draws = if lottery_type == LotteryType::Shuangseqiu {
                ShuangseqiuAPI::get_demo_data()
            } else {
                DaletouAPI::get_demo_data()
            };
            let truncated = demo_draws.into_iter().take(count).collect();
            Ok(LotteryData { draws: truncated, lottery_type })
        }
    }
}

#[tauri::command]
async fn predict_lottery(data: LotteryData, algorithm: String) -> Result<PredictionResult, String> {
    let prediction = match data.lottery_type {
        LotteryType::Shuangseqiu => ShuangseqiuPredictor::new().predict_next_draw(&data.draws, &algorithm),
        LotteryType::Daletou => DaletouPredictor::new().predict_next_draw(&data.draws, &algorithm),
    };
    Ok(prediction)
}

#[tauri::command]
async fn analyze_lottery_data(data: LotteryData) -> Result<AnalysisResult, String> {
    let analysis = match data.lottery_type {
        LotteryType::Shuangseqiu => ShuangseqiuPredictor::new().analyze_data(&data.draws),
        LotteryType::Daletou => DaletouPredictor::new().analyze_data(&data.draws),
    };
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
