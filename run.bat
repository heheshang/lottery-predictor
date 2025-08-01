@echo off
echo 正在启动彩票预测系统...
echo 请确保已安装Node.js 16+ 和 Rust 1.70+
echo.
echo 1. 安装前端依赖...
call npm install
if %errorlevel% neq 0 (
    echo 前端依赖安装失败
    pause
    exit /b 1
)

echo 2. 检查Rust依赖...
cd src-tauri
call cargo check
if %errorlevel% neq 0 (
    echo Rust依赖检查失败
    pause
    exit /b 1
)
cd ..

echo 3. 启动开发服务器...
call npm run tauri dev
if %errorlevel% neq 0 (
    echo 启动失败，请检查错误信息
    pause
    exit /b 1
)

echo 应用启动成功！
pause