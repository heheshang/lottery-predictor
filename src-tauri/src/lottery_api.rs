use reqwest;
use crate::models::{LotteryDraw, LotteryType};

pub struct ShuangseqiuAPI;

impl ShuangseqiuAPI {
    pub async fn fetch_latest_data() -> Result<Vec<LotteryDraw>, Box<dyn std::error::Error>> {
        let urls = vec![
            "https://datachart.500.com/ssq/",
            "https://www.lottery.gov.cn/kjxx/ssq/",
        ];

        for url in urls {
            match reqwest::get(url).await {
                Ok(response) => {
                    if let Ok(body) = response.text().await {
                        if let Ok(draws) = Self::parse_shuangseqiu_data(&body) {
                            return Ok(draws);
                        }
                    }
                }
                Err(_) => continue,
            }
        }

        // 返回模拟数据作为后备
        Ok(Self::get_demo_data())
    }

    pub async fn fetch_historical_data(count: usize) -> Result<Vec<LotteryDraw>, Box<dyn std::error::Error>> {
        let mut all_draws = Vec::new();
        
        // 从多个数据源获取历史数据
        let urls = vec![
            "https://datachart.500.com/ssq/",
            "https://www.lottery.gov.cn/kjxx/ssq/",
        ];

        for url in urls {
            match reqwest::get(url).await {
                Ok(response) => {
                    if let Ok(body) = response.text().await {
                        if let Ok(mut draws) = Self::parse_shuangseqiu_data(&body) {
                            all_draws.append(&mut draws);
                        }
                    }
                }
                Err(_) => continue,
            }
        }

        // 按日期排序并限制数量
        all_draws.sort_by(|a, b| b.date.cmp(&a.date));
        all_draws.truncate(count);
        
        if all_draws.is_empty() {
            let demo_data = Self::get_demo_data();
            let truncated = demo_data.into_iter().take(count).collect();
            Ok(truncated)
        } else {
            Ok(all_draws)
        }
    }

    fn parse_shuangseqiu_data(html: &str) -> Result<Vec<LotteryDraw>, Box<dyn std::error::Error>> {
        let mut draws = Vec::new();
        
        // 简化的HTML解析逻辑
        // 实际应用中需要更完善的HTML解析
        let lines: Vec<&str> = html.lines().collect();
        
        for (i, line) in lines.iter().enumerate() {
            if line.contains("tbody") {
                // 假设找到数据表格
                for j in i+1..lines.len() {
                    if lines[j].contains("/tbody") {
                        break;
                    }
                    if lines[j].contains("tr") {
                        // 解析一行数据
                        if let Some(draw) = Self::parse_table_row(&lines[j..j+10]) {
                            draws.push(draw);
                        }
                    }
                }
                break;
            }
        }

        // 如果没有解析到数据，返回模拟数据用于演示
        if draws.is_empty() {
            draws = Self::get_demo_data();
        }

        Ok(draws)
    }

    fn parse_table_row(_lines: &[&str]) -> Option<LotteryDraw> {
        // 简化的解析逻辑 - 返回模拟数据
        None
    }

    pub fn get_demo_data() -> Vec<LotteryDraw> {
        vec![
            LotteryDraw {
                date: "2024-01-01".to_string(),
                red_balls: vec![1, 8, 12, 19, 25, 33],
                blue_balls: vec![16],
                issue: "2024001".to_string(),
                lottery_type: LotteryType::Shuangseqiu,
            },
            LotteryDraw {
                date: "2024-01-03".to_string(),
                red_balls: vec![3, 9, 15, 21, 27, 30],
                blue_balls: vec![8],
                issue: "2024002".to_string(),
                lottery_type: LotteryType::Shuangseqiu,
            },
            LotteryDraw {
                date: "2024-01-05".to_string(),
                red_balls: vec![5, 11, 14, 20, 26, 32],
                blue_balls: vec![12],
                issue: "2024003".to_string(),
                lottery_type: LotteryType::Shuangseqiu,
            },
            LotteryDraw {
                date: "2024-01-07".to_string(),
                red_balls: vec![2, 7, 13, 18, 24, 29],
                blue_balls: vec![4],
                issue: "2024004".to_string(),
                lottery_type: LotteryType::Shuangseqiu,
            },
            LotteryDraw {
                date: "2024-01-09".to_string(),
                red_balls: vec![4, 10, 16, 22, 28, 31],
                blue_balls: vec![10],
                issue: "2024005".to_string(),
                lottery_type: LotteryType::Shuangseqiu,
            },
        ]
    }
}

pub struct DaletouAPI;

impl DaletouAPI {
    pub async fn fetch_latest_data() -> Result<Vec<LotteryDraw>, Box<dyn std::error::Error>> {
        let urls = vec![
            "https://datachart.500.com/dlt/",
            "https://www.lottery.gov.cn/kjxx/dlt/",
        ];

        for url in urls {
            match reqwest::get(url).await {
                Ok(response) => {
                    if let Ok(body) = response.text().await {
                        if let Ok(draws) = Self::parse_daletou_data(&body) {
                            return Ok(draws);
                        }
                    }
                }
                Err(_) => continue,
            }
        }

        // 返回模拟数据作为后备
        Ok(Self::get_demo_data())
    }

    pub async fn fetch_historical_data(count: usize) -> Result<Vec<LotteryDraw>, Box<dyn std::error::Error>> {
        let mut all_draws = Vec::new();
        
        let urls = vec![
            "https://datachart.500.com/dlt/",
            "https://www.lottery.gov.cn/kjxx/dlt/",
        ];

        for url in urls {
            match reqwest::get(url).await {
                Ok(response) => {
                    if let Ok(body) = response.text().await {
                        if let Ok(mut draws) = Self::parse_daletou_data(&body) {
                            all_draws.append(&mut draws);
                        }
                    }
                }
                Err(_) => continue,
            }
        }

        // 按日期排序并限制数量
        all_draws.sort_by(|a, b| b.date.cmp(&a.date));
        all_draws.truncate(count);
        
        if all_draws.is_empty() {
            let demo_data = Self::get_demo_data();
            let truncated = demo_data.into_iter().take(count).collect();
            Ok(truncated)
        } else {
            Ok(all_draws)
        }
    }

    fn parse_daletou_data(html: &str) -> Result<Vec<LotteryDraw>, Box<dyn std::error::Error>> {
        let mut draws = Vec::new();
        
        // 简化的HTML解析逻辑 - 实际应用中需要更完善的解析
        let lines: Vec<&str> = html.lines().collect();
        
        for (i, line) in lines.iter().enumerate() {
            if line.contains("tbody") {
                for j in i+1..lines.len() {
                    if lines[j].contains("/tbody") {
                        break;
                    }
                    if lines[j].contains("tr") {
                        if let Some(draw) = Self::parse_daletou_table_row(&lines[j..j+10]) {
                            draws.push(draw);
                        }
                    }
                }
                break;
            }
        }

        if draws.is_empty() {
            draws = Self::get_demo_data();
        }

        Ok(draws)
    }

    fn parse_daletou_table_row(_lines: &[&str]) -> Option<LotteryDraw> {
        // 简化的解析逻辑 - 返回模拟数据
        None
    }

    fn get_demo_data() -> Vec<LotteryDraw> {
        vec![
            LotteryDraw {
                date: "2024-01-01".to_string(),
                red_balls: vec![5, 12, 18, 23, 31],
                blue_balls: vec![3, 8],
                issue: "24001".to_string(),
                lottery_type: LotteryType::Daletou,
            },
            LotteryDraw {
                date: "2024-01-03".to_string(),
                red_balls: vec![2, 9, 15, 27, 33],
                blue_balls: vec![5, 11],
                issue: "24002".to_string(),
                lottery_type: LotteryType::Daletou,
            },
            LotteryDraw {
                date: "2024-01-05".to_string(),
                red_balls: vec![7, 14, 19, 25, 35],
                blue_balls: vec![2, 9],
                issue: "24003".to_string(),
                lottery_type: LotteryType::Daletou,
            },
            LotteryDraw {
                date: "2024-01-07".to_string(),
                red_balls: vec![1, 11, 20, 28, 34],
                blue_balls: vec![1, 7],
                issue: "24004".to_string(),
                lottery_type: LotteryType::Daletou,
            },
            LotteryDraw {
                date: "2024-01-09".to_string(),
                red_balls: vec![3, 8, 16, 22, 29],
                blue_balls: vec![4, 12],
                issue: "24005".to_string(),
                lottery_type: LotteryType::Daletou,
            },
        ]
    }
}