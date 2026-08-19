# ProcGovernor

<!-- languages -->
- 🇺🇸 [English](README.md)
- 🇨🇳 [中文 (简体)](README.zh-CN.md)

![GitHub Downloads (all assets, all releases)](https://img.shields.io/github/downloads/prohect/ProcGovernor/total)


一个用 Rust 编写的高性能 Windows 进程管理服务，基于配置文件自动为运行中的进程应用 CPU 亲和性、优先级、I/O 优先级、内存优先级和内核强制的 Job Object 亲和性规则。

> **⚠️ v3 配置格式**：规则改为键值形式（`name: prio=high; aff=pcores; ...`），并引入线程**池**（`prime+={ ... }`）与基于拓扑的 CPU 表达式。文件在首个非注释行写 `@version = 3` 即启用新格式；旧的 v2 位置字段格式仍可正常解析。迁移命令：`ProcGovernor.exe -migrate -in old.ini -out new.ini`。完整设计与取舍见 [DESIGN_V3.md](DESIGN_V3.md)。

## 概述

ProcGovernor 持续监控运行中的进程，并根据配置文件中定义的规则应用定制化的调度策略。它支持：

- **进程优先级管理**：设置进程优先级类（从空闲到实时）—— 参见 [优先级级别](#优先级级别)
- **CPU 亲和性**：将进程硬性绑定到特定的逻辑处理器（旧版 ≤64 核系统）—— 参见 [`apply_affinity()`](docs/zh-CN/apply.rs/apply_affinity.md)
- **CPU 集合**：跨所有处理器组的软性 CPU 偏好（现代 >64 核系统）—— 参见 [`apply_process_default_cpuset()`](docs/zh-CN/apply.rs/apply_process_default_cpuset.md)
- **Prime 线程池**：动态识别 CPU 密集型线程，并按每个池的比例设置钉到物理核心 —— 参见下方的 [Prime 线程池](#prime-线程池) 章节
- **理想处理器分配**：为最繁忙的 N 个线程提供软性线程到 CPU 提示 —— 参见下方的 [理想处理器分配](#理想处理器分配) 章节
- **I/O 优先级控制**：控制磁盘 I/O 调度优先级 —— 参见 [`apply_io_priority()`](docs/zh-CN/apply.rs/apply_io_priority.md)
- **内存优先级控制**：调整进程工作集的内存页面优先级 —— 参见 [`apply_memory_priority()`](docs/zh-CN/apply.rs/apply_memory_priority.md)
- **热重载**：自动检测并应用配置文件更改
- **规则频率**：控制每个进程规则的应用频率 —— 参见 [规则频率](#规则频率-every)

## 文档

| 主题 | 文档 |
|------|------|
| **v3 设计** | [DESIGN_V3.md](DESIGN_V3.md) - 配置格式规范、线程池模型、拓扑检测、迁移映射 |
| **架构** | [docs/zh-CN/main.rs/README.md](docs/zh-CN/main.rs/README.md) - 主循环和入口点 |
| **配置** | [docs/zh-CN/config.rs/README.md](docs/zh-CN/config.rs/README.md) - 配置解析和 CPU 规格 |
| **应用逻辑** | [docs/zh-CN/apply.rs/README.md](docs/zh-CN/apply.rs/README.md) - 如何将设置应用到进程 |
| **调度器** | [docs/zh-CN/scheduler.rs/README.md](docs/zh-CN/scheduler.rs/README.md) - Prime 线程调度器实现 |
| **CLI 选项** | [docs/zh-CN/cli.rs/README.md](docs/zh-CN/cli.rs/README.md) - 命令行参数 |
| **优先级级别** | [docs/zh-CN/priority.rs/README.md](docs/zh-CN/priority.rs/README.md) - 优先级枚举定义 |
| **Windows API** | [docs/zh-CN/winapi.rs/README.md](docs/zh-CN/winapi.rs/README.md) - Windows API 包装器 |
| **日志** | [docs/zh-CN/logging.rs/README.md](docs/zh-CN/logging.rs/README.md) - 错误跟踪和日志 |
| **ETW 监控** | [docs/zh-CN/event_trace.rs/README.md](docs/zh-CN/event_trace.rs/README.md) - 基于 ETW 的响应式进程监控 |

## 快速开始

1. 编译或下载发行版二进制文件
2. 下载 `config.ini` 和 `blacklist.ini` 到工作目录
3. 编辑 `config.ini` 以匹配你的 CPU 拓扑（参见[配置](#配置)部分）
4. 使用适当的权限运行：

```bash
# 基本用法，带控制台输出
ProcGovernor.exe -config my_config.ini -console

# 以管理员身份运行（推荐用于完整功能）
powershell -Command "Start-Process -FilePath './ProcGovernor.exe' -Verb RunAs -Wait"

# 显示所有可用选项
ProcGovernor.exe -helpall
```

## 功能特性

| 功能 | 说明 |
|------|------|
| **进程优先级** | 设置优先级类（空闲、低于标准、标准、高于标准、高、实时） |
| **Job Object 亲和性** | 内核强制的 CPU 亲和性（Windows Job Objects，防止进程和子进程绕过限制）。参见 [`apply_job_object_affinity()`](docs/zh-CN/apply.rs/apply_job_object_affinity.md) |
| **CPU 亲和性** | 旧版基于掩码的亲和性（≤64 核，[`SetProcessAffinityMask`](docs/zh-CN/apply.rs/apply_affinity.md)） |
| **CPU 集合** | 通过 Windows CPU Sets 软性偏好核心（支持 >64 核，[`SetProcessDefaultCpuSets`](docs/zh-CN/apply.rs/apply_process_default_cpuset.md)） |
| **拓扑检测** | 启动时自动检测物理核心、SMT 同核线程与 P/E 核类别，为 CPU 表达式内建值 `pcores`/`ecores`/`all` 提供数据（见 `-topology`） |
| **Prime 线程池** | 可重复的 `prime+=` 池把最热线程钉到物理核心：`ratio=1` 时每个选中线程独占一核，小数 ratio 产生以原优先级浮动的溢出线程；迟滞选择支持按池覆盖参数；全局核心账本避免池间与进程间撞核 |
| **理想处理器分配** | 与池相同的选择算法，但使用软性 `SetThreadIdealProcessorEx` 提示而非硬性钉核（v3 已可解析与校验 `ideal+=`，实际应用将在 step 5 落地 —— 见 [理想处理器分配](#理想处理器分配)） |
| **I/O 优先级** | 控制 I/O 优先级（极低、低、标准、高 - 需要管理员） |
| **内存优先级** | 极低、低、中、低于标准、标准 |
| **计时器分辨率** | 调整 Windows 系统计时器分辨率 |
| **热重载** | 配置文件变更时自动重新加载 |
| **ETW 进程监控** | 通过 Windows 事件跟踪实时检测进程启动/停止 |
| **规则等级** | 控制规则应用频率（每 N 次循环） |

另请参阅：[Timer Resolution Bench](https://github.com/valleyofdoom/TimerResolution)

> **关于 >64 核系统的说明：** CPU 亲和性（[`SetProcessAffinityMask`](docs/zh-CN/apply.rs/apply_affinity.md)）和 Job Object 亲和性只能在单个处理器组内工作（≤64 核）。对于 >64 核系统，请使用 CPU 集合，它可以跨所有处理器组工作，但为软性偏好。

### Prime 线程池

规则中的每个 `prime+={ ... }` 声明一个**线程池**。池是 v3 中唯一的 prime 构造：每个循环，池从匹配线程中选出最热的若干线程，并把它们钉到 `cpus` 集合中的物理核心上：

```ini
game.exe: prio=high; aff=all; every=1 \
        ; prime+={ n=1; cpus=pcores }                                 # 主逻辑线程：独占一个物理核心
        ; prime+={ n=1; cpus=pcores; on=render.dll, nvwgf2umx.dll }   # 主渲染线程：独占下一核
        ; prime+={ ratio=2; cpus=pcores; on=engine.dll }              # 辅助线程池：每核 2 个线程
```

**池的工作方式：**
- **选择**（每池每循环）：候选线程按 `on=` 起始模块前缀过滤，按 CPU 周期增量排序，以迟滞算法选出前 `n` 个 —— 已就位的线程高于 `keep` 即保留槽位，新线程须连续 `streak` 个循环高于 `entry` 才能进入（默认值来自 `@entry`/`@keep`/`@streak`，可按池覆盖）
- **放置**：设 `C` = `cpus` 中物理核心数，`k = floor(ratio)`，`n` 默认为 `floor(C * ratio)`。前 `min(n, C*k)` 个线程**每核一个线程**轮转放置（仍有效的旧位置不产生任何系统调用）；其余选中线程（小数 ratio 溢出）以**原始优先级**浮动于整个池
- **`span`（默认 1）**：每个第一梯队线程占用的逻辑 CPU 数，从池的环中依次发出（先发每个核的 smt0，因此多槽线程尽可能落在**不同的物理核心**上）。例：池 `5-7`、`span=2` 时发出 T1=`5;6`、T2=`7;5`、T3=`6;7`
- **`ratio=1`（默认）**：严格每核一线程；**`n=1`**：最热的单个线程独占一核
- **优先级**：第一梯队线程应用池的 `prio` 策略（默认 `boost1` 自动提升一档；模块上的 `!prio` 优先）；浮动线程保持原优先级
- **声明顺序重要**：先声明的池先挑线程、先占核。全局账本跨**所有**进程记录核心归属，因此重叠的池集合是依次切让而非冲突（同一规则内完全相同的集合仍会在加载时告警）
- **降级**：掉出选择的线程会被清除 CPU 集合并恢复原优先级

完整模型（含饥饿/溢出裁定）见 [DESIGN_V3.md](DESIGN_V3.md) 第 3 节。

**线程跟踪输出：**
当跟踪的进程退出时，为前 N 个线程记录详细统计信息：
- 线程 ID 和总 CPU 周期消耗
- 起始地址解析为 `module.dll+offset` 格式
- 内核时间和用户时间
- 线程优先级、基础优先级、上下文切换
- 线程状态和等待原因

### 理想处理器分配

`ideal+={ ... }` 规则为最活跃的线程分配首选处理器，使用与线程池**相同的迟滞选择**，但以软性 `SetThreadIdealProcessorEx` 提示代替硬性 CPU 集合钉核：每个列出的 CPU 对应一个最热线程，掉出选择时恢复原理想处理器，保留槽位不产生系统调用。

```ini
cs2.exe: ... ; ideal+={ cpus=*5; on=cs2.exe } ; ideal+={ cpus=*6; on=nvwgf2umx.dll }
```

> **当前状态（step 5 待落地）**：v3 已能解析并校验 `ideal+=`（配置可以先行写好，`-migrate` 的输出也是完整的），但尚未接线执行 —— 含 `ideal+=` 的规则在加载时会打印一条警告，提示在 step 5 前不会生效。v2 引擎的 ideal 实现不受影响，旧 v2 配置仍可正常使用。

### 理想处理器重置

当进程的 CPU 亲和性（affinity）更改后，ProcGovernor 会自动重设该进程内各线程的理想处理器分配，以避免 Windows 内核在亲和性更新后将过多线程截断到相同物理 CPU 核心的问题。

也可以通过 `reset_ideal=true` 为 CPU 集合更改启用此功能：

```ini
# 设置 CPU 集合为 ecores 后，将线程理想处理器重新分配到这些核心
game.exe: prio=normal; aff=all; set=ecores; reset_ideal=true
```

**工作原理：**
- 收集线程的总 CPU 时间并按降序排序
- 以轮询方式将理想处理器分配到配置的 CPU
- 应用小的随机偏移以避免聚集
- 在亲和性更改后自动运行，或在 `reset_ideal=true` 时在 CPU 集合更改后运行

详情请参见 [`reset_thread_ideal_processors()`](docs/zh-CN/apply.rs/reset_thread_ideal_processors.md)。



## 命令行选项

### 基本选项

| 选项 | 说明 |
|------|------|
| `-help` | 显示基本帮助 |
| `-helpall` | 显示详细帮助和示例 |
| `-console` | 输出到控制台而非日志文件 |
| `-config <file>` | 使用自定义配置文件（默认：`config.ini`） |
| `-blacklist <file>` | `-find` 模式的黑名单文件 |
| `-noUAC` | 不请求管理员权限 |
| `-interval <ms>` | 检查间隔，毫秒（默认：`5000`，最小：`16`） |
| `-resolution <0.0001ms>` | 设置计时器分辨率（如 `5210` = 0.5210ms，`0` = 不设置） |

### 运行模式

| 模式 | 说明 |
|------|------|
| `-find` | 记录具有默认亲和性的未管理进程 |
| `-convert` | 转换 Process Lasso 配置（`-in <file> -out <file>`）—— 输出 **v2** 格式，请再用 `-migrate` 迁移 |
| `-migrate` | 将 v2 配置文件迁移为 v3 语法（`-in <file> -out <file>`） |
| `-autogroup` | 自动将相同规则的进程合并为具名分组（`-in <file> -out <file>`）—— 仅支持 **v2** 文件 |
| `-topology` | 打印检测到的 CPU 拓扑（逐核心表、P/E 标签）及 `pcores`/`ecores`/`all` 内建值 |
| `-validate` | 验证配置文件语法（不运行） |
| `-processlogs` | 处理日志以查找新进程和搜索路径 |
| `-dryrun` | 显示将会更改的内容（不实际应用） |

### 调试选项

| 选项 | 说明 |
|------|------|
| `-loop <count>` | 运行循环次数（默认：无限） |
| `-logloop` | 每次循环开始时记录消息 |
| `-noDebugPriv` | 不请求 SeDebugPrivilege |
| `-noIncBasePriority` | 不请求 SeIncreaseBasePriorityPrivilege |
| `-noETW` | 不启动 ETW 进程监控 |
| `continuous_process_level_apply` | 每个循环重新应用进程级设置，而不是每个 PID 仅应用一次 |

完整 CLI 文档请参见 [cli.md](docs/zh-CN/cli.rs/README.md)。

## 配置

v3 配置文件以 `@version = 3` 开头，之后每行一条语句，共四种：

```ini
@version = 3
@entry = 0.30                          # 迟滞默认值：@entry/@keep/@streak
*pN01 = pcores - (0,1)                 # 别名 = CPU 表达式

game.exe: prio=high; aff=all; every=1 \        # 规则：名称: k=v; k=v ...
        ; prime+={ n=1; cpus=pcores }          #   池/理想规则可重复
browsers { chrome.exe, firefox.exe }: aff=ecores; io=low; every=4   # 分组
```

字段为键值形式且顺序无关；省略某个键即表示"不修改该项"。长规则可用下一行以 `;` 开头续行。解析是严格的：未知键、未定义别名、悬空 token 都会带行号报错（用 `-validate` 检查）。

> **从 v2 迁移**：运行 `ProcGovernor.exe -migrate -in old.ini -out new.ini`。没有 `@version` 行的文件仍按 v2 位置字段格式（`name:priority:job_affinity:affinity:...`）解析。

### Job Object 亲和性限制

`job` 键通过 Windows Job Objects 应用**内核强制的** CPU 亲和性。与普通的 `affinity`（子进程会继承但可以覆盖——子进程可以调用 `SetProcessAffinityMask` 来逃脱父进程的限制）不同，Job Object 亲和性由内核强制生效，进程及其所有子进程均无法绕过（绕过需要 Job Object API 访问权限和适当的令牌/特权）。

**与普通亲和性的关键区别：**

| 属性 | `job`（Job Object） | `aff`（SetProcessAffinityMask） |
|------|------------------------------|--------------------------------------|
| 强制级别 | 内核级 | 进程级 |
| 子进程继承 | 子进程继承限制且无法更改 | 子进程继承但可通过 `SetProcessAffinityMask` 覆盖 |
| 可否绕过 | 否（内核拒绝 `SetProcessAffinityMask`；绕过需要 Job Object API + 特权） | 是（子进程可对自身调用 `SetProcessAffinityMask`） |
| 退出后持久 | 是（命名对象） | 否 |

**用法：** 设置 `job` 限制进程到特定 CPU，再用 `aff` 设置更严格的子集。省略 `job` 即跳过（不创建 Job Object）。

```ini
# Job Object 限制到 E 核；进程亲和性也设为 E 核：
chrome.exe: prio=normal; job=ecores; aff=ecores; io=low

# Job Object 限制到 P 核；进程可看到所有 CPU（软亲和性不受限）：
game.exe: prio=high; job=pcores; aff=all

# 无 Job Object（旧版行为）：
notepad.exe: prio=normal; aff=pcores
```

参见 [`apply_job_object_affinity()`](docs/zh-CN/apply.rs/apply_job_object_affinity.md) 和 [`JobObjectManager`](docs/zh-CN/job_object.rs/JobObjectManager.md) 了解实现细节。

### CPU 表达式

任何需要 CPU 集合的位置（`job`、`aff`、`set`、池/理想的 `cpus`），值都是 CPU 表达式：

| 形式 | 示例 | 说明 |
|------|------|------|
| 内建值 | `pcores`、`ecores`、`all` | 按检测到的拓扑给出的逻辑索引（P = 最高效率类别）。天然免疫 HT 开关：取值跟随实际机器（`-topology` 可打印） |
| 范围 | `0-7` | 核心 0 到 7 |
| 单核 | `5` | 单个核心（非位掩码） |
| 列表 | `(0,2,4-6)` | 括号括起的单值/范围列表 |
| 十六进制掩码 | `0xFF` | 旧格式（≤64 核） |
| 别名 | `*pN01` | 引用 `*name = ...` 定义 |
| 集合运算 | `pcores - (0,1)`、`all - (5,6,7) + ecores` | `+` 并集、`-` 差集（此处列表必须加括号） |

**重要：** 普通数字表示核心索引，不是位掩码。超出机器逻辑 CPU 数量的索引会直接报错，笔误不会静默失效。

### 规则频率（`every`）

`every` 键控制规则的应用频率（默认：1）：

| 取值 | 频率 | 使用场景 |
|------|------|----------|
| `1` | 每次循环 | 关键进程（游戏、实时应用） |
| `2` | 每第 2 次循环 | 半关键进程 |
| `5` | 每第 5 次循环 | 后台工具 |
| `10` | 每第 10 次循环 | 极少变化的进程 |

### 优先级级别

| 类型 | 级别 |
|------|------|
| 进程 | `none`、`idle`、`below normal`、`normal`、`above normal`、`high`、`real time` |
| 线程 | `none`、`idle`、`lowest`、`below normal`、`normal`、`above normal`、`highest`、`time critical` |
| I/O | `none`、`very low`、`low`、`normal`、`high`（需要管理员） |
| 内存 | `none`、`very low`、`low`、`medium`、`below normal`、`normal` |

完整格式参考见 [config/config.ini](config/config.ini) 的头部注释（`-helpall` 也会打印）以及 [DESIGN_V3.md](DESIGN_V3.md)。

## 特权和能力

### 需要了解的内容

| 目标进程 | 无管理员 | 管理员 | 说明 |
|----------|---------|-------|------|
| 同用户进程 | ✅ 完全 | ✅ 完全 | 无需提权即可工作 |
| 已提升进程 | ❌ | ✅ 完全 | 需要管理员 |
| SYSTEM 进程 | ❌ | ✅ 完全 | 需要管理员 |
| 受保护进程 | ❌ | ❌ | 即使管理员也无法修改 |

| 规则 | 无管理员 | 管理员 | 说明 |
|------|---------|-------|------|
| 进程优先级 | ✅ | ✅ | 所有级别均可用 |
| CPU 亲和性 | ✅ | ✅ | 仅限 ≤64 核 |
| CPU 集合 | ✅ | ✅ | 适用于 >64 核 |
| Prime 调度 | ✅ | ✅ | 线程级 CPU 集合 |
| I/O 优先级 - 高 | ❌ | ✅ | 需要管理员（SeIncreaseBasePriorityPrivilege） |
| 内存优先级 | ✅ | ✅ | 所有级别均可用 |

**建议：** 以管理员权限运行以获得完整功能，特别是 I/O 优先级`high`和管理 SYSTEM 进程。

## 工具

### 试运行模式

预览更改内容而不实际应用：
```bash
ProcGovernor.exe -dryrun -noUAC -config test.ini
```

### 进程发现

使用 `-processlogs` 模式从日志中发现配置和黑名单中尚未包含的新进程。

**要求：**
- Everything 搜索工具，`es.exe` 在 PATH 中
- `-find` 模式生成的日志文件

**工作流：**
```bash
# 1. 扫描未管理的进程（按需或每日运行）
ProcGovernor.exe -find -console

# 2. 处理日志以查找新进程
ProcGovernor.exe -processlogs

# 3. 使用自定义配置和黑名单
ProcGovernor.exe -processlogs -config my_config.ini -blacklist my_blacklist.ini

# 4. 指定日志目录和输出文件
ProcGovernor.exe -processlogs -in mylogs -out results.txt
```

这会扫描 `logs/` 目录（或用 `-in` 指定）中的 `.find.log` 文件，提取进程名称，过滤掉已配置/黑名单中的进程，并使用 `es.exe` 搜索其余进程。结果保存到 `new_processes_results.txt`（或用 `-out` 指定），将每个进程与文件路径配对以便审查。

### 配置转换

转换 Process Lasso 配置文件（输出 **v2** 语法，随后请用 `-migrate` 迁移为 v3）：

```bash
ProcGovernor.exe -convert -in prolasso.ini -out my_config_v2.ini
ProcGovernor.exe -migrate -in my_config_v2.ini -out my_config.ini
```

### 配置迁移

将 v2 配置迁移为 v3 语法（规则、分组、别名、常量与注释全部保留；v2 prime 的每个分段生成一个 `prime+=` 池；cpuset 的 `@` 前缀变为 `reset_ideal=true`；`?N`/`??N` 变为 `track=N`）：

```bash
ProcGovernor.exe -migrate -in config_v2.ini -out config.ini
```

注意一处有意的语义差异：v2 的 prime 会让所有选中线程浮动于整个 CPU 集合，而迁移得到的 `prime+=` 池默认 `ratio=1`（每个线程独占一个物理核心）—— 通常隔离效果更好，但请检查你的池。

### 配置自动分组

> **仅支持 v2 文件**：自动分组工具早于 v3，解析的是位置字段格式。v3 配置请手工分组 —— 成员以逗号或换行分隔，且每个成员可以保留自己的注释行。

将规则字符串完全相同的进程自动合并为具名分组块：

```bash
ProcGovernor.exe -autogroup -in config_v2.ini -out config_grouped.ini
```

规则字符串完全一致的条目将合并到 `grp_N { }` 块中，成员按字母顺序排列。若整行长度小于 128 个字符，则输出为单行格式；否则以 `: ` 分隔成员并换行，每行不超过 128 个字符。

**输入：**
```ini
explorer.exe:none:*a:*e:0:none:none:0:4
cmd.exe:none:*a:*e:0:none:none:0:4
notepad.exe:none:*a:*e:0:none:none:0:4
```

**输出：**
```ini
grp_0 { cmd.exe: explorer.exe: notepad.exe }:none:*a:*e:0:none:none:0:4
```

前导部分（`@常量`、`*别名` 及注释行）原样保留。规则间的单行注释在重新分组时会被丢弃。

实现请参见 [`sort_and_group_config()`](docs/zh-CN/config.rs/sort_and_group_config.md)。

### 配置验证

运行前验证配置文件语法：

```bash
ProcGovernor.exe -validate -config config.ini
```

检查：
- 语法错误
- 未定义的 CPU 别名
- 无效的优先级值
- 格式错误的进程组

## 构建

```bash
# 通过 rustup 安装 Rust（选择 MSVC 构建工具）
cargo build --release
```

二进制文件位于 `target/release/ProcGovernor.exe`。

对于 rust-analyzer 支持，还需安装 MSBuild 和 Windows 11 SDK。

## 工作原理

ProcGovernor 持续监控运行中的进程，并应用配置的规则，包括进程优先级、CPU 亲和性/集合、I/O/内存优先级、Prime 线程池和理想处理器提示。每次循环先取进程快照，按 CPU 周期为线程排序，再由各池决定放置方案（迟滞选择 + 按 ratio 分配核心），最后由执行器只应用差异 —— 保留槽位不产生任何系统调用。全局账本避免池之间、进程之间的核心冲突。它使用 ETW 进行响应式进程检测，并支持配置文件的热重载。

详细架构和实现请参见 [docs/main.md](docs/zh-CN/main.rs/README.md)。

## 已知行为

7. **自身子进程上出现 `[SET_AFFINITY][ACCESS_DENIED]`**：当本服务派生了子进程（例如由计划任务运行器附加的 `conhost.exe`，或 UAC 重启动时产生的进程），而该子进程的名称恰好匹配某条配置规则时，服务会尝试对其应用亲和性，并向 `.find.log` 写入如下一行：

   ```
   apply_config: [SET_AFFINITY][ACCESS_DENIED]  6976-conhost.exe
   ```

   这是**预期行为** —— 服务会对快照中所有名称匹配的进程应用规则，包括自身短暂存活的子进程。该子进程会在主循环启动前被终止（见启动清理逻辑），因此此条目每次运行最多出现一次，可安全忽略。

8. **`[OPEN][ACCESS_DENIED]` 按线程去重**：当 [`apply_process_level()`](docs/zh-CN/main.rs/apply_process_level.md)/[`apply_thread_level()`](docs/zh-CN/main.rs/apply_thread_level.md) 因 `ACCESS_DENIED`（或其他错误）无法打开某进程或线程时，该错误仅对每个唯一的 `(pid, tid, 进程名, 操作)` 组合写入一次 `.find.log`。每次获取快照后，去重映射表会与当前快照对账：PID 已退出或被其他可执行文件复用的条目将被清除，因此若同一进程名在新 PID 下再次出现，错误将重新触发一次。同名可执行文件的多个并发实例（如具有不同 PID 的多个 `svchost.exe`）被独立跟踪——某个实例被拒绝访问，不会压制其他同名但不同 PID 实例的错误输出。

错误去重实现请参见 [`is_new_error()`](docs/zh-CN/logging.rs/is_new_error.md)。

## 已知限制

1. **CPU 亲和性 ≤64 核**：旧版 SetProcessAffinityMask API 只能在单个处理器组内工作。对于 >64 核系统，请使用 CPU 集合。

2. **Job Object 亲和性 ≤64 核**：`JOB_OBJECT_LIMIT_AFFINITY` 掩码是 64 位值，内核强制的 Job Object 亲和性仅限于单个处理器组（≤64 逻辑处理器）。所有 CPU 索引均 ≥64 时将不会创建 Job Object。

3. **多组/NUMA 系统**：本项目尚未在多个处理器组或 NUMA 系统上测试。v3 线程池通过 CPU 集合钉核（设计上支持处理器组），但旧的 `ideal` 路径与 v2 引擎仍假定处理器组 0；`ideal+=` 的完整多组支持将随其 step 5 的落地一并提供。具有 >64 逻辑处理器或多个 CPU 组的系统可能会遇到意外行为。

4. **受保护进程**：如 `csrss.exe` 和 `smss.exe` 之类的进程无法修改，即使有管理员权限。

5. **提权时的控制台输出**：使用 UAC 提权时运行 `-console`， Elevated 进程会在新窗口中启动并立即关闭。请使用日志文件输出。

6. **线程起始地址解析**：需要管理员权限和 SeDebugPrivilege。无提权时，起始地址显示为 `0x0`。

7. **计时器分辨率**：系统计时器分辨率影响循环精度。非常低的值（<1ms）可能会影响系统稳定性。

## 贡献

欢迎提交问题和拉取请求。

请尝试更新此 README 时更新提交 SHA：**[29c0140](https://github.com/Prohect/ProcGovernor/tree/29c0140cfc5ad80a5ee53fea0ce61fedb90783aa)**。这让开发者能够对比最新源码以理解变更。

## 许可证

详见 [LICENSE](LICENSE) 文件。
