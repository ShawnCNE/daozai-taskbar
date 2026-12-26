# 岛仔 · 任务栏优化版

基于 [小唐的Token 和岛仔贡献者发布的原版 v0.6.80](https://github.com/Renly1994/xiaotang-daozai/releases/tag/v0.6.80) 制作的非官方 Windows x64 版本。主要改进底部任务栏中的通知和常显布局，支持嵌入与胶囊两种样式。

**[下载免安装包 ZIP](https://github.com/ShawnCNE/daozai-taskbar/releases/download/v0.6.80-taskbar.1/Daozai-Portable-v0.6.80-Taskbar-x64.zip)**　·　**[下载安装包 EXE](https://github.com/ShawnCNE/daozai-taskbar/releases/download/v0.6.80-taskbar.1/Daozai-Setup-v0.6.80-Taskbar-x64.exe)**　·　[校验值](https://github.com/ShawnCNE/daozai-taskbar/releases/download/v0.6.80-taskbar.1/SHA256SUMS.txt)　·　[发布页](https://github.com/ShawnCNE/daozai-taskbar/releases/tag/v0.6.80-taskbar.1)

![岛内通知出现、延长和收起的动画](docs/images/taskbar-inline.gif)

*使用模拟数据渲染的通知切换预览。*

## 相比原版优化了什么

| 场景 | 相比原版的变化 |
| --- | --- |
| 收到提醒 | 岛仔的通知和短提示在岛内单行显示，播放歌词时也一样。停入任务栏时，岛仔不再额外弹出重复的 Windows 横幅。 |
| 内容较长 | 根据图标、标题、正文和按钮计算宽度。空间不够时，岛沿任务栏空位延长，仍放不下的文字用省略号收尾。 |
| 通知出现和消失 | 常显内容和通知以淡入淡出配合轻微滑动交替显示，宽度随之过渡。连续调节音量时直接更新数值，避免反复播放入场动画。 |
| 鼠标悬停展开 | 面板底色跟随相邻任务栏空白处的实际颜色。无法取色时，使用 Windows 深色或浅色主题。 |
| 左下角常显 | 屏幕左缘留白从 12 个逻辑点减至 5 个，并缩小首个组件前的间距。 |
| 开启性能三联环 | 三联环已居中，保留原来的位置和尺寸。时钟、温度等按可见字形对齐，减少并排显示时的高低差。 |

这些变化针对岛仔停入底部任务栏的状态。任务栏自动隐藏或空位不足时，沿用原版的底部停靠行为。其他应用独立发出的 Windows 通知仍由对应应用和系统控制。

## 试用和安装

- **先试用**　从系统托盘退出正在运行的岛仔，解压免安装包，双击 `daozai.exe`。在设置中选择任务栏停靠，位置选左侧。退出后重新启动原版即可切回。
- **安装**　运行安装包。选择原安装目录会覆盖原程序，建议保留[原版安装包](https://github.com/Renly1994/xiaotang-daozai/releases/tag/v0.6.80)。
- **版本和数据**　程序内部版本仍为 `0.6.80`，与原版共用设置和数据。此构建未经代码签名，后续安装官方更新可能覆盖这些改动。

## 源码与许可

- 以 [Renly1994/xiaotang-daozai 的 v0.6.80 源码](https://github.com/Renly1994/xiaotang-daozai/tree/v0.6.80) 为基础。[查看本次代码改动](https://github.com/ShawnCNE/daozai-taskbar/commit/3e92fbce157ac350a201fa0dd4b69528e52314eb)。
- [使用指南](docs/USAGE.md)　·　[原项目说明和构建方法](https://github.com/Renly1994/xiaotang-daozai/blob/v0.6.80/README.md)　·　[依赖说明](docs/DEPENDENCIES.md)
- 此次构建启用了 `sdk-js` 和 `sdk-material`，CPU 探测组件沿用原版 v0.6.80 安装包中的文件。
- 原项目版权归小唐的Token 和 Daozai 贡献者所有。沿用 [MIT 许可](LICENSE)，第三方许可见下载包内的 `THIRD_PARTY_NOTICES.txt`。
