<script setup>
import { ref, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { ElMessage } from 'element-plus';
import 'element-plus/dist/index.css';

const lotteryData = ref([]);
const prediction = ref(null);
const analysis = ref(null);
const loading = ref(false);
const selectedAlgorithm = ref('frequency');
const algorithms = ref([]);
const historyCount = ref(20);
const selectedLotteryType = ref('shuangseqiu');
const lotteryTypes = ref([
  { value: 'shuangseqiu', label: '双色球' },
  { value: 'daletou', label: '大乐透' }
]);

onMounted(async () => {
  await loadAlgorithms();
  await loadLotteryData();
});

async function loadAlgorithms() {
  try {
    algorithms.value = await invoke('get_available_algorithms');
  } catch (error) {
    console.error('Failed to load algorithms:', error);
  }
}

async function loadLotteryData() {
  loading.value = true;
  try {
    const data = await invoke('fetch_historical_lottery_data', { 
      count: historyCount.value,
      lottery_type: selectedLotteryType.value 
    });
    lotteryData.value = data.draws;
    await analyzeData();
  } catch (error) {
    ElMessage.error('Failed to load lottery data');
    console.error(error);
  } finally {
    loading.value = false;
  }
}

async function predictNextDraw() {
  if (lotteryData.value.length === 0) {
    ElMessage.warning('Please load lottery data first');
    return;
  }

  loading.value = true;
  try {
    const data = { 
      draws: lotteryData.value,
      lottery_type: selectedLotteryType.value 
    };
    prediction.value = await invoke('predict_lottery', { 
      data, 
      algorithm: selectedAlgorithm.value 
    });
    ElMessage.success('Prediction completed!');
  } catch (error) {
    ElMessage.error('Failed to generate prediction');
    console.error(error);
  } finally {
    loading.value = false;
  }
}

async function analyzeData() {
  if (lotteryData.value.length === 0) return;
  
  try {
    const data = { 
      draws: lotteryData.value,
      lottery_type: selectedLotteryType.value 
    };
    analysis.value = await invoke('analyze_lottery_data', { data });
  } catch (error) {
    ElMessage.error('Failed to analyze data');
    console.error(error);
  }
}

function formatBalls(balls) {
  return balls.map(ball => ball.toString().padStart(2, '0')).join(' ');
}

function getAlgorithmLabel(algo) {
  const labels = {
    'frequency': '频率分析',
    'hot_cold': '冷热号分析',
    'statistical': '统计分析',
    'machine_learning': '机器学习'
  };
  return labels[algo] || algo;
}

function getLotteryTypeLabel(type) {
  const labels = {
    'shuangseqiu': '双色球',
    'daletou': '大乐透'
  };
  return labels[type] || type;
}

function getHotNumbers() {
  return analysis.value ? analysis.value.hot_red_numbers.slice(0, 10) : [];
}

function getColdNumbers() {
  return analysis.value ? analysis.value.cold_red_numbers.slice(0, 10) : [];
}
</script>

<template>
  <div class="app">
    <el-container>
      <el-header>
        <h1>🎯 彩票预测系统</h1>
        <p>基于历史数据的智能预测</p>
      </el-header>

      <el-main>
        <el-row :gutter="20">
          <el-col :span="16">
            <el-card class="prediction-card">
              <template #header>
                <div class="card-header">
                  <span>🔮 号码预测</span>
                  <el-button 
                    type="primary" 
                    @click="predictNextDraw"
                    :loading="loading"
                  >
                    🎲 开始预测
                  </el-button>
                </div>
              </template>

              <el-row :gutter="12" class="prediction-controls">
                <el-col :span="8">
                  <el-form-item label="彩票类型">
                    <el-select v-model="selectedLotteryType" placeholder="选择彩票类型" @change="loadLotteryData">
                      <el-option
                        v-for="type in lotteryTypes"
                        :key="type.value"
                        :label="type.label"
                        :value="type.value"
                      />
                    </el-select>
                  </el-form-item>
                </el-col>
                <el-col :span="8">
                  <el-form-item label="算法选择">
                    <el-select v-model="selectedAlgorithm" placeholder="选择预测算法">
                      <el-option
                        v-for="algo in algorithms"
                        :key="algo"
                        :label="getAlgorithmLabel(algo)"
                        :value="algo"
                      />
                    </el-select>
                  </el-form-item>
                </el-col>
                <el-col :span="8">
                  <el-form-item label="历史数据条数">
                    <el-input-number 
                      v-model="historyCount" 
                      :min="10" 
                      :max="100"
                      @change="loadLotteryData"
                    />
                  </el-form-item>
                </el-col>
              </el-row>

              <div v-if="prediction" class="prediction-result">
                <h3>🎯 预测结果</h3>
                <div class="balls-display">
                  <div class="red-balls">
                    <span class="ball red-ball" 
                          v-for="ball in prediction.predicted_red_balls" 
                          :key="ball">
                      {{ ball.toString().padStart(2, '0') }}
                    </span>
                  </div>
                  <div class="blue-balls">
                    <span class="ball blue-ball"
                          v-for="ball in prediction.predicted_blue_balls"
                          :key="ball">
                      {{ ball.toString().padStart(2, '0') }}
                    </span>
                  </div>
                </div>
                <div class="confidence">
                  置信度: {{ (prediction.confidence * 100).toFixed(1) }}%
                  <br>
                  算法: {{ getAlgorithmLabel(prediction.algorithm_used) }}
                  <br>
                  彩票类型: {{ getLotteryTypeLabel(selectedLotteryType) }}
                </div>
              </div>
            </el-card>

            <el-card class="history-card">
              <template #header>
                <span>📊 历史开奖数据</span>
              </template>
              
              <el-table :data="lotteryData" style="width: 100%" max-height="400">
                <el-table-column prop="date" label="日期" width="120" />
                <el-table-column prop="issue" label="期号" width="100" />
                <el-table-column label="红球" width="200">
                  <template #default="{ row }">
                    <div class="red-balls">
                      <span class="mini-ball red-mini" 
                            v-for="ball in row.red_balls" 
                            :key="ball">
                        {{ ball.toString().padStart(2, '0') }}
                      </span>
                    </div>
                  </template>
                </el-table-column>
                <el-table-column label="蓝球" width="120">
                  <template #default="{ row }">
                    <span class="mini-ball blue-mini"
                          v-for="ball in row.blue_balls"
                          :key="ball"
                    >
                      {{ ball.toString().padStart(2, '0') }}
                    </span>
                  </template>
                </el-table-column>
              </el-table>
            </el-card>
          </el-col>

          <el-col :span="8">
            <el-card class="analysis-card">
              <template #header>
                <span>📈 数据分析</span>
              </template>

              <div v-if="analysis">
                <h4>🔥 红球热号排行</h4>
                <div class="number-list">
                  <div v-for="(item, index) in getHotNumbers()" 
                       :key="item[0]" 
                       class="number-item">
                    <span class="rank">{{ index + 1 }}</span>
                    <span class="number red-number">{{ item[0] }}</span>
                    <span class="frequency">{{ (item[1] * 100).toFixed(1) }}%</span>
                  </div>
                </div>

                <h4>❄️ 红球冷号排行</h4>
                <div class="number-list">
                  <div v-for="(item, index) in getColdNumbers()" 
                       :key="item[0]" 
                       class="number-item">
                    <span class="rank">{{ index + 1 }}</span>
                    <span class="number red-number">{{ item[0] }}</span>
                    <span class="frequency">{{ (item[1] * 100).toFixed(1) }}%</span>
                  </div>
                </div>

                <h4>🔵 蓝球热号排行</h4>
                <div class="number-list">
                  <div v-for="(item, index) in analysis.hot_blue_numbers.slice(0, 10)" 
                       :key="item[0]" 
                       class="number-item">
                    <span class="rank">{{ index + 1 }}</span>
                    <span class="number blue-number">{{ item[0] }}</span>
                    <span class="frequency">{{ (item[1] * 100).toFixed(1) }}%</span>
                  </div>
                </div>

                <h4>🔷 蓝球冷号排行</h4>
                <div class="number-list">
                  <div v-for="(item, index) in analysis.cold_blue_numbers.slice(0, 10)" 
                       :key="item[0]" 
                       class="number-item">
                    <span class="rank">{{ index + 1 }}</span>
                    <span class="number blue-number">{{ item[0] }}</span>
                    <span class="frequency">{{ (item[1] * 100).toFixed(1) }}%</span>
                  </div>
                </div>
              </div>
            </el-card>
          </el-col>
        </el-row>
      </el-main>
    </el-container>
  </div>
</template>

<style scoped>
.app {
  min-height: 100vh;
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
}

.el-header {
  background: rgba(255, 255, 255, 0.1);
  backdrop-filter: blur(10px);
  text-align: center;
  padding: 20px 0;
  color: white;
}

.el-header h1 {
  margin: 0 0 10px 0;
  font-size: 2.5em;
  font-weight: 300;
}

.el-header p {
  margin: 0;
  opacity: 0.8;
  font-size: 1.2em;
}

.el-main {
  padding: 20px;
}

.el-card {
  margin-bottom: 20px;
  border-radius: 15px;
  box-shadow: 0 8px 32px rgba(0, 0, 0, 0.1);
  backdrop-filter: blur(10px);
  border: 1px solid rgba(255, 255, 255, 0.2);
}

.card-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  font-size: 1.2em;
  font-weight: 600;
}

.prediction-controls {
  margin-bottom: 20px;
}

.prediction-result {
  text-align: center;
  padding: 20px;
}

.balls-display {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 20px;
  margin: 20px 0;
}

.red-balls {
  display: flex;
  gap: 10px;
  flex-wrap: wrap;
  justify-content: center;
}

.ball {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 50px;
  height: 50px;
  border-radius: 50%;
  font-weight: bold;
  color: white;
  font-size: 1.2em;
  box-shadow: 0 4px 8px rgba(0, 0, 0, 0.2);
  transition: transform 0.3s ease;
}

.ball:hover {
  transform: scale(1.1);
}

.red-ball {
  background: linear-gradient(135deg, #ff6b6b, #ff4757);
  border: 2px solid #ff4757;
}

.blue-ball {
  background: linear-gradient(135deg, #3742fa, #2f3542);
  border: 2px solid #3742fa;
}

.mini-ball {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 30px;
  height: 30px;
  border-radius: 50%;
  font-size: 0.8em;
  font-weight: bold;
  color: white;
  margin: 0 2px;
}

.red-mini {
  background: #ff4757;
}

.blue-mini {
  background: #3742fa;
}

.confidence {
  margin-top: 20px;
  font-size: 1.1em;
  color: #666;
}

.number-list {
  max-height: 300px;
  overflow-y: auto;
}

.number-item {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 8px 12px;
  margin: 4px 0;
  background: rgba(0, 0, 0, 0.05);
  border-radius: 8px;
  transition: background 0.3s ease;
}

.number-item:hover {
  background: rgba(0, 0, 0, 0.1);
}

.rank {
  font-weight: bold;
  color: #667eea;
}

.number {
  font-weight: bold;
  font-size: 1.2em;
}

.frequency {
  color: #666;
  font-size: 0.9em;
}

.red-number {
  color: #ff4757;
  font-weight: bold;
}

.blue-number {
  color: #3742fa;
  font-weight: bold;
}

h3, h4 {
  color: #333;
  margin-bottom: 15px;
}

.el-table {
  border-radius: 10px;
  overflow: hidden;
}

@media (max-width: 768px) {
  .el-row {
    flex-direction: column;
  }
  
  .el-col {
    width: 100%;
  }
  
  .ball {
    width: 40px;
    height: 40px;
    font-size: 1em;
  }
}
</style>

<style>
body {
  margin: 0;
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', 'Roboto', 'Oxygen',
    'Ubuntu', 'Cantarell', 'Fira Sans', 'Droid Sans', 'Helvetica Neue',
    sans-serif;
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
}

* {
  box-sizing: border-box;
}
</style>