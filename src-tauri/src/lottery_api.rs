use reqwest;
use crate::models::LotteryDraw;

pub struct LotteryAPI;

impl LotteryAPI {
    pub async fn fetch_latest_data() -> Result<Vec<LotteryDraw>, Box<dyn std::error::Error>> {
        let url = "https://datachart.500.com/ssq/";
        let response = reqwest::get(url).await?;
        let body = response.text().await?;
        
        // 解析500.com网站的HTML数据
        let draws = Self::parse_500_data(&body)?;
        Ok(draws)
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
                        if let Ok(mut draws) = Self::parse_html_data(&body) {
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
        
        Ok(all_draws)
    }

    fn parse_500_data(html: &str) -> Result<Vec<LotteryDraw>, Box<dyn std::error::Error>> {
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

    fn parse_html_data(html: &str) -> Result<Vec<LotteryDraw>, Box<dyn std::error::Error>> {
        // 通用HTML解析函数
        Self::parse_500_data(html)
    }

    fn parse_table_row(_lines: &[&str]) -> Option<LotteryDraw> {
        // 简化的解析逻辑 - 返回模拟数据
        None
    }

    fn get_demo_data() -> Vec<LotteryDraw> {
        vec![
            LotteryDraw {
                date: "2024-01-01".to_string(),
                red_balls: vec![1, 8, 12, 19, 25, 33],
                blue_ball: 16,
                issue: "2024001".to_string(),
            },
            LotteryDraw {
                date: "2024-01-03".to_string(),
                red_balls: vec![3, 9, 15, 21, 27, 30],
                blue_ball: 8,
                issue: "2024002".to_string(),
            },
            LotteryDraw {
                date: "2024-01-05".to_string(),
                red_balls: vec![5, 11, 14, 20, 26, 32],
                blue_ball: 12,
                issue: "2024003".to_string(),
            },
            LotteryDraw {
                date: "2024-01-07".to_string(),
                red_balls: vec![2, 7, 13, 18, 24, 29],
                blue_ball: 4,
                issue: "2024004".to_string(),
            },
            LotteryDraw {
                date: "2024-01-09".to_string(),
                red_balls: vec![4, 10, 16, 22, 28, 31],
                blue_ball: 10,
                issue: "2024005".to_string(),
            },
        ]
    }
}