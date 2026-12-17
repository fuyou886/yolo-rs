#ifndef PARADISE_API_H
#define PARADISE_API_H

#include <stdint.h>
#include <sys/types.h>
#include <stddef.h>

// 库默认使用混淆后的导出符号名，调用时使用下面声明的 C++ 方法名。
// 调试时可以定义 PARADISE_DISABLE_OPAQUE_ABI；库和调用方必须使用相同设置，否则会链接失败。
#if !defined(PARADISE_DISABLE_OPAQUE_ABI) && \
    (defined(__clang__) || defined(__GNUC__))
#define PARADISE_API_BINARY_NAME(name) __asm__(name)
#else
#define PARADISE_API_BINARY_NAME(name)
#endif

// 选择要叠加偏移量的陀螺仪数据。GYRO 是已校准数据，UNCAL 是未校准数据，ALL 同时选择两种。
#define PARADISE_GYRO_MASK_GYRO (1u << 0)
#define PARADISE_GYRO_MASK_UNCAL (1u << 1)
#define PARADISE_GYRO_MASK_ALL (PARADISE_GYRO_MASK_GYRO | PARADISE_GYRO_MASK_UNCAL)

// 断点命中时，每个寄存器选择一种操作：NONE 不处理，READ 保存当前值，WRITE 写入设定值。
#define PARADISE_BP_OP_NONE    0x0
#define PARADISE_BP_OP_READ    0x1
#define PARADISE_BP_OP_WRITE   0x2
#define PARADISE_BP_MAX_POINTS 16  // 一次最多配置的断点数。
#define PARADISE_BP_MAX_RECORDS 256  // 每个断点最多保存的记录数。

#define PARADISE_HWBP_MAX_POINTS PARADISE_BP_MAX_POINTS
#define PARADISE_HWBP_MAX_RECORDS PARADISE_BP_MAX_RECORDS
#define PARADISE_PTEBP_MAX_POINTS PARADISE_BP_MAX_POINTS
#define PARADISE_PTEBP_MAX_RECORDS PARADISE_BP_MAX_RECORDS
#define PARADISE_CLONEBP_MAX_POINTS PARADISE_BP_MAX_POINTS
#define PARADISE_CLONEBP_MAX_RECORDS PARADISE_BP_MAX_RECORDS

// 页表断点的坐标采集设置。把一种 POINT_COORD 值填入断点配置的 reserved 字段即可启用，填 0 则关闭。
// 每个断点只能选择一种方式；宏名标出了用于提取对象和坐标的寄存器。
#define PARADISE_PTEBP_MAX_COORD_SAMPLES 2048  // 一次最多读取的坐标样本数。
#define PARADISE_PTEBP_POINT_COORD_X0_Q0_Q1_Q2             (1U << 0)
#define PARADISE_PTEBP_POINT_COORD_X20_XY_X8_Z_X9          (1U << 1)
#define PARADISE_PTEBP_POINT_COORD_X19_XY_X9_Z_X8          (1U << 2)
#define PARADISE_PTEBP_POINT_COORD_X19_Q0_Q1_Q2            (1U << 3)
#define PARADISE_PTEBP_POINT_COORD_X22_XY_X8_Z_X10         (1U << 4)
#define PARADISE_PTEBP_POINT_COORD_MASK                     \
    (PARADISE_PTEBP_POINT_COORD_X0_Q0_Q1_Q2 |              \
     PARADISE_PTEBP_POINT_COORD_X20_XY_X8_Z_X9 |           \
     PARADISE_PTEBP_POINT_COORD_X19_XY_X9_Z_X8 |           \
     PARADISE_PTEBP_POINT_COORD_X19_Q0_Q1_Q2 |             \
     PARADISE_PTEBP_POINT_COORD_X22_XY_X8_Z_X10)

#define PARADISE_IPI_SAMPLE_DEFAULT_INTERVAL_US 8333  // IPI 默认采样间隔，单位为微秒。
#define PARADISE_IPI_SAMPLE_MAX_CAPACITY 4096  // IPI 采样缓冲容量和单次读取条数的上限。

#define PARADISE_UDP_MAX_PAYLOAD      2048U  // 每个包最多保存 2048 字节的 UDP 数据。
#define PARADISE_UDP_READ_MAX         32U  // 一次最多读取 32 个包。
#define PARADISE_UDP_F_TRUNC          (1U << 0)  // 包数据被截断时，packet.flags 中会设置这一位。
#define PARADISE_UDP_BIND_ABI_VERSION 1U  // 绑定请求的版本号，由封装自动填写。
#define PARADISE_UDP_READ_ABI_VERSION 1U  // 读取请求的版本号，由封装自动填写。
#define PARADISE_UDP_STATE_RUNNING     (1U << 0)  // read_req.out_flags 的这一位表示抓包已开启。
#define PARADISE_UDP_STATE_EXACT_BOUND (1U << 1)  // read_req.out_flags 的这一位表示已绑定到一个 Socket。

// MSM 绘制颜色使用 0xAARRGGBB，坐标使用显示原生方向的像素位置。
#define PARADISE_MSM_MAX_COMMANDS 512U
#define PARADISE_MSM_MAX_PACKET (128U * 1024U)
#define PARADISE_MSM_MAX_GLYPHS 2048U
#define PARADISE_MSM_MAX_WIDTH 4096U
#define PARADISE_MSM_MAX_HEIGHT 4096U
#define PARADISE_MSM_MAX_REFRESH_HZ 240U
#define PARADISE_MSM_BACKEND_MSM 2U
#define PARADISE_MSM_BACKEND_MEDIATEK 3U
#define PARADISE_MSM_PIXEL_ABI 2U
#define PARADISE_MSM_CAP_PIXEL_FRAME (1U << 0)
#define PARADISE_MSM_CAP_SET_REFRESH (1U << 1)
#define PARADISE_MSM_FORMAT_ARGB8888_PREMULTIPLIED 1U
#define PARADISE_MSM_MAX_FRAME_BYTES (4096U * 4096U * 4U)

// 选择断点的触发条件。READ、WRITE 和 READ_WRITE 用于监视内存访问，EXECUTE 用于监视指令执行。
enum paradise_bp_type {
    PARADISE_BP_EMPTY = 0,  // 未配置断点。
    PARADISE_BP_READ = 1,  // 目标地址被读取时触发。
    PARADISE_BP_WRITE = 2,  // 目标地址被写入时触发。
    PARADISE_BP_READ_WRITE = 3,  // 目标地址被读取或写入时触发。
    PARADISE_BP_EXECUTE = 4,  // 执行目标地址的指令时触发。

    PARADISE_HWBP_EMPTY = PARADISE_BP_EMPTY,
    PARADISE_HWBP_READ = PARADISE_BP_READ,
    PARADISE_HWBP_WRITE = PARADISE_BP_WRITE,
    PARADISE_HWBP_READ_WRITE = PARADISE_BP_READ_WRITE,
    PARADISE_HWBP_EXECUTE = PARADISE_BP_EXECUTE,
};

using paradise_hwbp_type = paradise_bp_type;

// 选择哪些线程触发断点。硬件断点和页表断点按进程主线程划分 MAIN_THREAD 和 OTHER_THREADS。
// 克隆页断点按 initialize() 指定的线程划分；ALL_THREADS 都表示同一进程的全部线程。
enum paradise_bp_scope {
    PARADISE_BP_MAIN_THREAD = 0,
    PARADISE_BP_OTHER_THREADS = 1,
    PARADISE_BP_ALL_THREADS = 2,

    PARADISE_HWBP_MAIN_THREAD = PARADISE_BP_MAIN_THREAD,
    PARADISE_HWBP_OTHER_THREADS = PARADISE_BP_OTHER_THREADS,
    PARADISE_HWBP_ALL_THREADS = PARADISE_BP_ALL_THREADS,
};

using paradise_hwbp_scope = paradise_bp_scope;

// 寄存器和记录字段的编号，供 PARADISE_BP_SET_MASK、PARADISE_BP_GET_MASK 使用。
enum paradise_bp_register {
    PARADISE_REG_PC = 0,
    PARADISE_REG_HIT_COUNT,
    PARADISE_REG_LR,
    PARADISE_REG_SP,
    PARADISE_REG_ORIG_X0,
    PARADISE_REG_SYSCALLNO,
    PARADISE_REG_PSTATE,
    PARADISE_REG_X0,
    PARADISE_REG_X1,
    PARADISE_REG_X2,
    PARADISE_REG_X3,
    PARADISE_REG_X4,
    PARADISE_REG_X5,
    PARADISE_REG_X6,
    PARADISE_REG_X7,
    PARADISE_REG_X8,
    PARADISE_REG_X9,
    PARADISE_REG_X10,
    PARADISE_REG_X11,
    PARADISE_REG_X12,
    PARADISE_REG_X13,
    PARADISE_REG_X14,
    PARADISE_REG_X15,
    PARADISE_REG_X16,
    PARADISE_REG_X17,
    PARADISE_REG_X18,
    PARADISE_REG_X19,
    PARADISE_REG_X20,
    PARADISE_REG_X21,
    PARADISE_REG_X22,
    PARADISE_REG_X23,
    PARADISE_REG_X24,
    PARADISE_REG_X25,
    PARADISE_REG_X26,
    PARADISE_REG_X27,
    PARADISE_REG_X28,
    PARADISE_REG_X29,
    PARADISE_REG_FPSR,
    PARADISE_REG_FPCR,
    PARADISE_REG_Q0,
    PARADISE_REG_Q1,
    PARADISE_REG_Q2,
    PARADISE_REG_Q3,
    PARADISE_REG_Q4,
    PARADISE_REG_Q5,
    PARADISE_REG_Q6,
    PARADISE_REG_Q7,
    PARADISE_REG_Q8,
    PARADISE_REG_Q9,
    PARADISE_REG_Q10,
    PARADISE_REG_Q11,
    PARADISE_REG_Q12,
    PARADISE_REG_Q13,
    PARADISE_REG_Q14,
    PARADISE_REG_Q15,
    PARADISE_REG_Q16,
    PARADISE_REG_Q17,
    PARADISE_REG_Q18,
    PARADISE_REG_Q19,
    PARADISE_REG_Q20,
    PARADISE_REG_Q21,
    PARADISE_REG_Q22,
    PARADISE_REG_Q23,
    PARADISE_REG_Q24,
    PARADISE_REG_Q25,
    PARADISE_REG_Q26,
    PARADISE_REG_Q27,
    PARADISE_REG_Q28,
    PARADISE_REG_Q29,
    PARADISE_REG_Q30,
    PARADISE_REG_Q31,
    PARADISE_REG_COUNT,
};

using paradise_hwbp_register = paradise_bp_register;

// 设置 record 中某个寄存器的操作方式。reg 使用 PARADISE_REG_*，op 使用 PARADISE_BP_OP_*。
// 例如，把 X0 对应的操作设为 READ，就会在断点命中时把 X0 的值保存到记录中。
#define PARADISE_BP_SET_MASK(record, reg, op)                       \
    do {                                                            \
        int byte_index = (reg) >> 2;                                \
        int bit_offset = ((reg) & 0x3) << 1;                        \
        (record)->mask[byte_index] &= ~(0x3 << bit_offset);         \
        (record)->mask[byte_index] |= ((op) & 0x3) << bit_offset;   \
    } while (0)

// 读取某个寄存器当前的操作设置，返回 NONE、READ 或 WRITE 对应的值。
#define PARADISE_BP_GET_MASK(record, reg) \
    (((record)->mask[(reg) >> 2] >> (((reg) & 0x3) << 1)) & 0x3)

// 断点命中时保存的记录。同一断点会把相同 PC 的命中合并到一条记录，并累加 hit_count。
// mask 决定各寄存器是保存当前值，还是使用记录中的值改写寄存器；通过 SET_MASK 宏修改。
struct paradise_bp_record {
    uint8_t mask[18];  // 每个字段占 2 位，使用 PARADISE_BP_SET_MASK 和 PARADISE_BP_GET_MASK 访问。
    uint64_t hit_count;  // 这条记录累计匹配到的命中次数。
    uint64_t pc;  // 触发断点时的指令地址，也用于区分不同记录。
    uint64_t lr;  // 返回地址寄存器 X30。
    uint64_t sp;  // 栈指针。
    uint64_t orig_x0;  // 系统调用入口保存的 X0 值。
    int32_t syscallno;  // 保存的系统调用号。
    uint32_t syscallno_padding;  // 对齐用字段，填写记录时保持为 0。
    uint64_t pstate;  // 处理器状态寄存器。
    // 通用寄存器 X0 到 X29。
    uint64_t x0, x1, x2, x3, x4, x5, x6, x7, x8, x9;
    uint64_t x10, x11, x12, x13, x14, x15, x16, x17, x18, x19;
    uint64_t x20, x21, x22, x23, x24, x25, x26, x27, x28, x29;
    uint32_t fpsr;  // 浮点运算状态。
    uint32_t fpcr;  // 浮点运算控制设置。
    // 128 位浮点和向量寄存器 Q0 到 Q31。
    __uint128_t q0, q1, q2, q3, q4, q5, q6, q7, q8, q9;
    __uint128_t q10, q11, q12, q13, q14, q15, q16, q17, q18, q19;
    __uint128_t q20, q21, q22, q23, q24, q25, q26, q27, q28, q29;
    __uint128_t q30, q31;
};

// 一个断点的配置。安装前先把结构体清零，再填写地址、类型、长度和线程范围。
struct paradise_bp_point_config {
    uint64_t address;  // 目标进程中的指令地址或内存地址。
    uint32_t type;  // 触发条件，使用 paradise_bp_type 中的值。
    uint32_t length;  // 监视的字节数。硬件断点取 1..8；页表断点和克隆页断点固定为 4。
    uint32_t scope;  // 线程范围，使用 paradise_bp_scope 中的值。
    uint32_t reserved;  // 默认填 0。页表断点可以在这里填写一种 PARADISE_PTEBP_POINT_COORD_* 设置。
};

// 查询断点配置时返回的数据。points 中只有前 point_count 项有效。
struct paradise_bp_config {
    int32_t tgid;  // 目标进程 ID；克隆页断点返回 initialize() 选中的线程 ID。
    uint32_t point_count;  // 当前配置的断点数量。
    uint64_t num_brps;  // CPU 支持的硬件执行断点槽位数；页表断点和克隆页断点返回 0。
    uint64_t num_wrps;  // CPU 支持的硬件内存观察点槽位数；页表断点和克隆页断点返回 0。
    paradise_bp_point_config points[PARADISE_BP_MAX_POINTS];  // 各断点的配置，按下标访问。
};

using paradise_hwbp_record = paradise_bp_record;
using paradise_ptebp_record = paradise_bp_record;
using paradise_clonebp_record = paradise_bp_record;
using paradise_hwbp_point_config = paradise_bp_point_config;
using paradise_ptebp_point_config = paradise_bp_point_config;
using paradise_clonebp_point_config = paradise_bp_point_config;
using paradise_hwbp_config = paradise_bp_config;
using paradise_ptebp_config = paradise_bp_config;
using paradise_clonebp_config = paradise_bp_config;

// 页表断点采集到的对象坐标。
// x_bits、y_bits、z_bits 保存 float 的原始位。使用时把这些位复制到 float 变量中。
struct paradise_ptebp_coord_sample {
    uint64_t sequence;  // 样本的更新序号，用于筛选上次读取之后发生的更新。
    uint64_t hit_count;  // 采集这份坐标时的命中计数。
    uint64_t pc;  // 采集坐标时的指令地址。
    uint64_t component;  // 这份坐标对应的对象地址。
    uint32_t x_bits;  // X 坐标的 float 位表示。
    uint32_t y_bits;  // Y 坐标的 float 位表示。
    uint32_t z_bits;  // Z 坐标的 float 位表示。
    uint32_t reserved;  // 保留字段。
};

// IPI 读取到的用户态通用寄存器现场。valid 为 1 时，寄存器字段有效。
struct paradise_ipi_regs {
    uint64_t x[31];  // 通用寄存器 X0 到 X30，下标对应寄存器编号。
    uint64_t sp;  // 栈指针。
    uint64_t pc;  // 采集现场时的指令地址。
    uint64_t pstate;  // 处理器状态。
    uint32_t valid;  // 1 表示已取得目标线程的现场，0 表示未取得。
    uint32_t is_user;  // 1 表示现场来自用户态，0 表示未取得用户态现场。
};

// 浮点现场的数据来源，通过 paradise_ipi_fp_regs::fp_source 查询。
enum paradise_ipi_fp_source {
    PARADISE_IPI_FP_SOURCE_MEMORY = 0,  // 来自线程保存的浮点现场。
    PARADISE_IPI_FP_SOURCE_HARDWARE = 1,  // 来自目标线程所在 CPU 的浮点寄存器。
    PARADISE_IPI_FP_SOURCE_UNSUPPORTED = 2,  // 本次未能提供浮点现场。
};

// IPI 读取到的通用寄存器和浮点现场。gp.valid 和 valid 分别标记两部分是否有效。
struct paradise_ipi_fp_regs {
    paradise_ipi_regs gp;  // 通用寄存器现场。
    uint8_t q_pad[8];  // 保留字节，返回 0。
    uint8_t q[32][16];  // Q0 到 Q31 的原始数据，每个寄存器占 16 字节。
    uint32_t fpsr;  // 浮点运算状态。
    uint32_t fpcr;  // 浮点运算控制设置。
    uint64_t timestamp_ns;  // 浮点现场采集完成时的 CLOCK_MONOTONIC 时间，单位为纳秒。
    uint32_t valid;  // 1 表示 q、fpsr、fpcr 和 timestamp_ns 有效，0 表示不可用。
    uint32_t fp_source;  // 浮点现场来源，使用 paradise_ipi_fp_source 中的值。
};

// 最近一次成功启动 IPI 采样后的统计。停止采样会保留累计计数，重新启动会清零。
// 运行时各字段分别读取，不代表同一瞬间的统计快照。
struct paradise_ipi_sampler_stats {
    uint64_t attempts;  // 尝试采样的累计次数。
    uint64_t valid;  // 成功取得目标线程用户态现场的次数。
    uint64_t not_running;  // 目标未运行或无法跨核采样而跳过的次数。
    uint64_t invalid;  // IPI 已完成，但未取得目标线程用户态现场的次数。
    uint64_t send_errors;  // 发送 IPI 失败的次数。
    uint64_t coalesced;  // 已有待执行采样任务时，被合并的定时触发次数。
    uint64_t overwritten;  // 缓冲区满后被覆盖丢弃的快照总数。
    uint32_t tid;  // 采样目标线程 ID；主动停止采样后为 0。
    uint32_t running;  // 1 表示仍在采样，0 表示尚未启动或已经停止。
    uint32_t capacity;  // 配置的采样缓冲容量；主动停止采样后为 0。
    uint32_t buffered;  // 尚未取走的快照数，含读取失败后待重试的记录，可能超过 capacity。
};

// 抓到的一个 IPv4 UDP 包。payload 只保存 UDP 数据，不包含 IP 头和 UDP 头。
struct paradise_udp_packet {
    uint64_t seq;  // 本轮抓包的包序号，从 1 开始；重新开始或改绑 Socket 后重新计数。
    uint64_t ts_ns;  // 抓包时间，使用 CLOCK_MONOTONIC，单位为纳秒。
    uint32_t src_ip;  // 源 IPv4 地址，使用网络字节序。
    uint32_t dst_ip;  // 目标 IPv4 地址，使用网络字节序。
    uint16_t src_port;  // 源端口，已转换成本机字节序，可直接使用。
    uint16_t dst_port;  // 目标端口，已转换成本机字节序，可直接使用。
    uint16_t payload_len;  // payload 中有效数据的字节数；截断时是实际保留下来的长度。
    uint16_t flags;  // 包含 PARADISE_UDP_F_TRUNC 时，表示这个包的数据被截断。
    uint32_t sock_uid;  // 接收这个包的 Socket 所属 UID。
    uint32_t reserved;  // 保留字段，返回 0。
    uint8_t payload[PARADISE_UDP_MAX_PAYLOAD];  // UDP 数据，只读取前 payload_len 字节。
};

// udp_capture_bind_fd 的绑定结果。请求字段由方法自动填写。
// 换绑到另一个 Socket 会清空队列并增加 out_generation；重复绑定同一个 Socket 会保留队列和编号。
struct paradise_udp_bind_req {
    uint32_t version;  // 接口版本，由方法填为 PARADISE_UDP_BIND_ABI_VERSION。
    int32_t pid;  // 被抓包的目标进程 ID。
    int32_t target_fd;  // 目标进程里的 UDP Socket 文件描述符。
    uint32_t flags;  // 保留字段，填 0。
    uint64_t out_generation;  // 绑定后的会话编号，用于识别是否换过目标 Socket。
    uint64_t out_cutover_ns;  // 本次绑定成功时的 CLOCK_MONOTONIC 时间，单位为纳秒。
    uint64_t reserved[2];  // 保留字段，填 0。
};

// udp_capture_read 的读取结果。请求字段由方法自动填写。
// 重新开始抓包或换绑到另一个 Socket 后，generation 会增加，captured 和 overflow 会重新计数。
struct paradise_udp_read_req {
    uint32_t version;  // 接口版本，由方法填为 PARADISE_UDP_READ_ABI_VERSION。
    uint32_t reserved;  // 保留字段，填 0。
    uint64_t buf;  // 接收数据的 paradise_udp_packet 数组地址。
    uint32_t max_count;  // 数组最多能接收的包数，范围为 1..32。
    uint32_t out_count;  // 这次实际写入数组的包数。
    uint64_t overflow;  // 本轮抓包中，因队列已满而被覆盖的包数。
    uint64_t captured;  // 本轮累计抓到的包数，包括已经读走或被覆盖的包。
    uint64_t generation;  // 这批数据所属的会话编号。
    uint64_t cutover_ns;  // 这次读取队列时的 CLOCK_MONOTONIC 时间，单位为纳秒。
    uint32_t out_flags;  // 抓包状态，使用 PARADISE_UDP_STATE_* 判断是否开启、是否绑定 Socket。
    uint32_t reserved2;  // 保留字段，填 0。
};

static_assert(sizeof(paradise_bp_record) == 848,
              "paradise_bp_record ABI mismatch");
static_assert(alignof(paradise_bp_record) == 16,
              "paradise_bp_record alignment mismatch");
static_assert(offsetof(paradise_bp_record, syscallno) == 64 &&
              offsetof(paradise_bp_record, pstate) == 72 &&
              offsetof(paradise_bp_record, q0) == 336,
              "paradise_bp_record field layout mismatch");
static_assert(sizeof(paradise_bp_point_config) == 24,
              "paradise_bp_point_config ABI mismatch");
static_assert(sizeof(paradise_bp_config) == 408,
              "paradise_bp_config ABI mismatch");
static_assert(offsetof(paradise_bp_config, points) == 24,
              "paradise_bp_config field layout mismatch");
static_assert(sizeof(paradise_ptebp_coord_sample) == 48,
              "paradise_ptebp_coord_sample ABI mismatch");
static_assert(sizeof(paradise_udp_packet) == 2088,
              "paradise_udp_packet ABI mismatch");
static_assert(offsetof(paradise_udp_packet, payload) == 40,
              "paradise_udp_packet payload offset mismatch");
static_assert(sizeof(paradise_udp_bind_req) == 48,
              "paradise_udp_bind_req ABI mismatch");
static_assert(sizeof(paradise_udp_read_req) == 64,
              "paradise_udp_read_req ABI mismatch");
static_assert(offsetof(paradise_udp_bind_req, out_generation) == 16 &&
              offsetof(paradise_udp_read_req, buf) == 8 &&
              offsetof(paradise_udp_read_req, generation) == 40 &&
              offsetof(paradise_udp_read_req, out_flags) == 56,
              "paradise UDP field layout mismatch");

static_assert(sizeof(paradise_ipi_regs) == 280,
              "paradise_ipi_regs ABI mismatch");
static_assert(offsetof(paradise_ipi_regs, sp) == 248 &&
              offsetof(paradise_ipi_regs, pc) == 256 &&
              offsetof(paradise_ipi_regs, pstate) == 264 &&
              offsetof(paradise_ipi_regs, valid) == 272 &&
              offsetof(paradise_ipi_regs, is_user) == 276,
              "paradise_ipi_regs field layout mismatch");
static_assert(sizeof(paradise_ipi_fp_regs) == 824,
              "paradise_ipi_fp_regs ABI mismatch");
static_assert(offsetof(paradise_ipi_fp_regs, q) == 288 &&
              offsetof(paradise_ipi_fp_regs, fpsr) == 800 &&
              offsetof(paradise_ipi_fp_regs, fpcr) == 804 &&
              offsetof(paradise_ipi_fp_regs, timestamp_ns) == 808 &&
              offsetof(paradise_ipi_fp_regs, valid) == 816 &&
              offsetof(paradise_ipi_fp_regs, fp_source) == 820,
              "paradise_ipi_fp_regs field layout mismatch");
static_assert(sizeof(paradise_ipi_sampler_stats) == 72,
              "paradise_ipi_sampler_stats ABI mismatch");
static_assert(offsetof(paradise_ipi_sampler_stats, tid) == 56 &&
              offsetof(paradise_ipi_sampler_stats, running) == 60 &&
              offsetof(paradise_ipi_sampler_stats, capacity) == 64 &&
              offsetof(paradise_ipi_sampler_stats, buffered) == 68,
              "paradise_ipi_sampler_stats field layout mismatch");

struct paradise_msm_status {
    uint32_t abi, width, height, backend;  // backend 为 PARADISE_MSM_BACKEND_*。
    uint32_t attached, enabled, visible, blocked;
    int32_t last_error;  // 内核错误码；0 表示未记录错误。
    uint32_t plane, max_commands, max_packet;
    uint64_t published, accepted, commits, failures;
    uint32_t reserved[4];
};

struct paradise_msm_refresh_status {
    uint64_t requested, handled, attempts, commits, retries, noops;
    uint32_t target_hz, running;
    int32_t last_error;
    uint32_t reserved;
};

// 单色 Unicode 字模：每行 ceil(width/8) 字节，高位像素在前；未用字节填 0。
// width、height、advance 范围为 1..64；codepoint 填 Unicode 码点。
struct paradise_msm_glyph {
    uint32_t codepoint, width, height, advance;
    uint8_t bits[512];
};

static_assert(sizeof(paradise_msm_status) == 96, "paradise_msm_status ABI mismatch");
static_assert(offsetof(paradise_msm_status, published) == 48,
              "paradise_msm_status sequence offset mismatch");
static_assert(sizeof(paradise_msm_refresh_status) == 64,
              "paradise_msm_refresh_status ABI mismatch");
static_assert(sizeof(paradise_msm_glyph) == 528, "paradise_msm_glyph ABI mismatch");

struct paradise_msm_frame;

// 无需开启绘制即可查询。width/height 为 0 表示尚未固定画布；否则重开必须匹配。
struct paradise_msm_caps {
    uint32_t abi, features, max_width, max_height, max_frame_bytes, format;
    uint32_t width, height, refresh_hz, attached;
    uint32_t reserved[6];
};
static_assert(sizeof(paradise_msm_caps) == 64, "paradise_msm_caps ABI mismatch");

// 返回 bool 的接口用 true 表示调用成功；有输出参数时，应在成功后读取结果。
// 断点接口中的 point_index、record_index 和 start_index 都从 0 开始计数。
class paradise_driver {
private:
    pid_t pid;
    int fd;
    uint32_t touch_x_proportion = 0;
    uint32_t touch_y_proportion = 0;
    paradise_msm_frame *msm_frame = nullptr;

    int install_driver_fd() PARADISE_API_BINARY_NAME("p_d9e1fc6b24fab117");
    void ensure_connected() PARADISE_API_BINARY_NAME("p_10c704d4211304c5");

public:

    // 创建对象时尝试连接已加载的 Paradise 驱动。连接失败后，这个对象的驱动调用会失败。
    paradise_driver() PARADISE_API_BINARY_NAME("p_0bb7a995a7fab87d");

    // 关闭驱动连接和 MSM 绘制，停止它启动的 UDP 抓包和 IPI 采样。
    ~paradise_driver() PARADISE_API_BINARY_NAME("p_25da1fd05b260ffa");

    // 设置后续内存读写、模块查询、断点和 UDP 抓包使用的目标 PID。
    // 这里只保存 ID，不检查进程是否存在；clonebp 也支持用目标线程的 TID 作为这个 ID。
    void initialize(pid_t target_pid)
        PARADISE_API_BINARY_NAME("p_02c4b0d20c5c5cee");

    // 按进程名查找 PID。name 必须指向以空字符结尾的字符串。
    // 找到时返回 PID；未找到或调用失败时返回 0。
    pid_t get_pid(const char *name)
        PARADISE_API_BINARY_NAME("p_f71738232233861b");

    // 查询当前目标进程中指定模块的起始地址，调用前先用 initialize() 选择进程。
    // name 是以空字符结尾的模块名；找不到模块或调用失败时返回 0。
    uintptr_t get_module_base(const char *name)
        PARADISE_API_BINARY_NAME("p_ccf66831679d5ba0");

    // 给陀螺仪的 X、Y 轴数据分别加上 x、y 偏移量，Z 轴保持不变。
    // type_mask 使用 PARADISE_GYRO_MASK_*，填 0 表示两种数据都选；enable=false 时停止叠加偏移。
    bool gyro_update(float x, float y,
                     uint32_t type_mask = PARADISE_GYRO_MASK_ALL,
                     bool enable = true)
        PARADISE_API_BINARY_NAME("p_8b7bd86d6994f813");

    // 查询 check_pid 是否存活。调用成功后，alive_out 中的 1 表示存活，0 表示不存在。
    // alive_out 必须有效；返回 false 表示查询失败。
    bool is_process_alive(pid_t check_pid, int *alive_out)
        PARADISE_API_BINARY_NAME("p_448af80cb939db97");

    // 获取 PID 位图。bitmap 至少分配 8192 字节，bitmap_size 填实际缓冲区大小。
    // 位图的第 n 位为 1，表示 PID n 在列表中；可表示的 PID 范围是 0..65535。
    // process_count_out 可以传 nullptr，传入有效指针时会返回统计到的进程数。
    bool list_processes(uint8_t *bitmap, size_t bitmap_size,
                        size_t *process_count_out)
        PARADISE_API_BINARY_NAME("p_52fe5ca87b63ba68");

    // 读取 target_pid 所属进程主线程的 TPIDR_EL0，也就是保存线程本地存储地址的寄存器。
    // 失败时返回 0。
    uintptr_t get_main_thread_elf0(pid_t target_pid)
        PARADISE_API_BINARY_NAME("p_c707678af87d2a1c");

    // 读取 tid 指定线程的 TPIDR_EL0 值，失败时返回 0。
    uintptr_t get_thread_tpidr_el0(pid_t tid)
        PARADISE_API_BINARY_NAME("p_a4a7096734a1a796");

    // 读取 tid 指定线程的 PACGA 密钥。lo、hi 分别接收低 64 位和高 64 位，两个指针都必须有效。
    // algo 可以传 nullptr；需要算法编号时，传入指针接收。
    bool get_thread_pacga_key(pid_t tid, uint64_t *lo, uint64_t *hi,
                              uint32_t *algo = nullptr)
        PARADISE_API_BINARY_NAME("p_f5e89508bbe4c125");

    // 读取 tid 指定线程的 PACIA 密钥。lo、hi 分别接收低 64 位和高 64 位，两个指针都必须有效。
    // algo 可以传 nullptr；需要算法编号时，传入指针接收。
    bool get_thread_pacia_key(pid_t tid, uint64_t *lo, uint64_t *hi,
                              uint32_t *algo = nullptr)
        PARADISE_API_BINARY_NAME("p_f034ee5989a70928");

    // 把 target_tid 当前的 PACGA 密钥设置给 tid，返回值表示设置是否成功。
    bool bind_thread_pacga_key(pid_t tid, pid_t target_tid)
        PARADISE_API_BINARY_NAME("p_038a79f09709a350");

    // 从目标进程的 addr 地址读取 size 字节，写入调用方的 buffer。
    // 调用前先设置目标 PID，buffer 至少能容纳 size 字节；失败时返回 false。
    bool read(uintptr_t addr, void *buffer, size_t size)
        PARADISE_API_BINARY_NAME("p_668648ae6071fb0a");

    // 把调用方 buffer 中的 size 字节写入目标进程的 addr 地址。
    // 调用前先设置目标 PID，buffer 必须包含完整的 size 字节数据；失败时返回 false。
    bool write(uintptr_t addr, void *buffer, size_t size)
        PARADISE_API_BINARY_NAME("p_53cce3880e2ac65b");

    // 传入屏幕宽高，单位为像素，两个值都必须大于 1。
    // 成功后即可调用 touch_down、touch_move；它们的 X 坐标沿屏幕短边，Y 坐标沿长边。
    bool touch_init(int abs_screen_x, int abs_screen_y)
        PARADISE_API_BINARY_NAME("p_b1f3384c6f6878d2");

    // 按下 slot 对应的触点。slot 范围是 0..9，x、y 使用 touch_init 约定的屏幕坐标。
    // 移动已经按下的触点要调用 touch_move，重复 touch_down 不会改变位置。
    bool touch_down(int slot, int x, int y)
        PARADISE_API_BINARY_NAME("p_d6f2709a2216c992");
    // 移动 slot 对应的触点。slot 和坐标的含义与 touch_down 相同，调用前先完成 touch_init。
    bool touch_move(int slot, int x, int y)
        PARADISE_API_BINARY_NAME("p_1e41118ea37f1bb5");

    // 抬起 slot 对应的触点，slot 范围是 0..9。
    bool touch_up(int slot)
        PARADISE_API_BINARY_NAME("p_3ffdaf808ba67e87");

    // 发送原始触摸事件：command=2 表示按下，3 表示移动，4 表示抬起。
    // x、y 使用触摸设备的原始坐标，这个接口不会按屏幕尺寸换算。
    // mask 的低 10 位选择触点，第 n 位对应 slot n；mask=0 时选择 slot 9。
    bool touch_event(uint32_t command, uint32_t x, uint32_t y,
                     uint16_t mask)
        PARADISE_API_BINARY_NAME("p_3d3dc0ed474110d9");

    // 启用绘制，自动选择 MSM 或 MediaTek DRM 后端。
    // 尺寸范围为 1..4096 × 1..4096，刷新率范围为 1..240。
    // 同时仅允许一个绘制连接；尺寸固定到重启，刷新率可通过 msm_set_refresh_rate 更新。
    // MSM 接口失败时设置 errno。同一个对象的绘制方法应串行调用。
    bool msm_init(uint32_t width, uint32_t height, uint32_t refresh_hz = 120)
        PARADISE_API_BINARY_NAME("p_625f45ab11c63802");

    // 查询像素传输 ABI；旧内核返回 ENOTTY，失败时清零输出。不创建显示连接。
    bool msm_get_caps(paradise_msm_caps *caps_out)
        PARADISE_API_BINARY_NAME("p_8b9f73d7f3c6a101");
    // 提交原生方向的预乘 0xAARRGGBB 像素；小端内存按 BGRA 排列。
    // stride 为每行字节数，须四字节对齐且不超过 16384；bytes 必须等于 stride*height。
    // 不可与未结束的图元帧混用。EAGAIN 表示缓冲繁忙，本帧没有发布。
    // 调用期间像素不可修改；返回后可以复用。sequence_out 是发布序号，不是显示完成通知。
    bool msm_submit_pixels(const void *pixels, uint32_t width, uint32_t height,
                           uint32_t stride, uint64_t bytes, uint64_t *sequence_out = nullptr)
        PARADISE_API_BINARY_NAME("p_8b9f73d7f3c6a102");
    // 更新已打开连接的主动刷新上限，范围 1..240；不修改画布尺寸。
    bool msm_set_refresh_rate(uint32_t refresh_hz)
        PARADISE_API_BINARY_NAME("p_8b9f73d7f3c6a103");

    // 关闭绘制并隐藏画面，释放字模和帧缓存。可以重复调用。
    void msm_close()
        PARADISE_API_BINARY_NAME("p_d507f58c387c3cab");

    // 开始一帧。默认清空旧画面；preserve_pixels=true 时保留已提交的像素。
    // 开始帧和追加图元只修改本地缓存，msm_end_frame 才提交整帧。
    bool msm_begin_frame(bool preserve_pixels = false)
        PARADISE_API_BINARY_NAME("p_95c5016b7af87030");
    bool msm_cancel_frame()
        PARADISE_API_BINARY_NAME("p_977c50b8fc76336a");

    // 线宽范围为 1..32；线段端点和图元起点坐标范围为 -16384..16384。
    bool msm_draw_line(int x, int y, int end_x, int end_y,
                       uint32_t thickness, uint32_t argb)
        PARADISE_API_BINARY_NAME("p_c714901e77282e39");
    // 矩形参数为左上角和宽高；宽高范围为 1..16384。
    bool msm_draw_rectangle(int x, int y, int width, int height,
                            uint32_t thickness, uint32_t argb)
        PARADISE_API_BINARY_NAME("p_1d56eb95264c8e41");
    bool msm_draw_filled_rectangle(int x, int y, int width, int height, uint32_t argb)
        PARADISE_API_BINARY_NAME("p_3c271a8c2750689c");
    // UTF-8 文本最长 4096 字节，scale 范围为 1..8；非 ASCII 字符需先上传字模。
    bool msm_draw_text(int x, int y, uint32_t scale, uint32_t argb, const char *text)
        PARADISE_API_BINARY_NAME("p_1d156df5181ae967");
    // Draw 失败后整帧不可提交，需先 cancel。提交失败保留本地帧供重试。
    // sequence_out 可为 nullptr；返回的是发布序号，不表示屏幕已完成显示。
    bool msm_end_frame(uint64_t *sequence_out = nullptr)
        PARADISE_API_BINARY_NAME("p_f762a117c4b393c4");

    // 请求隐藏当前画面，不关闭绘制连接；下次成功提交帧时重新启用显示。
    bool msm_hide()
        PARADISE_API_BINARY_NAME("p_c946779be6f49742");

    // 上传或替换 glyph->codepoint 对应的字模，供后续提交的文本帧使用。
    // glyph 必须有效；字段范围和位图布局见 paradise_msm_glyph，最多保存 2048 个不同码点。
    // 字模保留到 msm_close() 或对象析构，替换字模不会自动重画已发布的画面。
    bool msm_upload_glyph(const paradise_msm_glyph *glyph)
        PARADISE_API_BINARY_NAME("p_4b4e26d46c16d3dc");

    // 查询绘制后端、画面状态和帧序号，成功时写入 status_out；status_out 必须有效。
    // published 是已发布的帧序号，accepted 是驱动已接受的帧序号，均不代表屏幕已完成显示。
    bool msm_get_status(paradise_msm_status *status_out)
        PARADISE_API_BINARY_NAME("p_5fb6eb5603d4d018");

    // 查询主动刷新线程及提交统计，成功时写入 status_out；status_out 必须有效。
    // target_hz 是目标刷新率，不是实测 FPS；requested/handled 是刷新通知序号，不是帧序号。
    // commits 统计主动提交成功次数，不表示屏幕实际显示帧数。
    bool msm_get_refresh_status(paradise_msm_refresh_status *status_out)
        PARADISE_API_BINARY_NAME("p_0fe06f66afcfc447");

    // 在当前目标进程中安装硬件断点。points 指向配置数组，point_count 范围是 1..16。
    // 每项要填写非零地址、触发类型、1..8 字节的长度和线程范围；安装失败时返回 false。
    bool hwbp_set(const paradise_bp_point_config *points, size_t point_count)
        PARADISE_API_BINARY_NAME("p_7c34596de783111a");

    // 移除驱动当前安装的全部硬件断点。
    bool hwbp_remove()
        PARADISE_API_BINARY_NAME("p_4a288cc36e5aae6e");

    // 查询当前硬件断点配置和 CPU 支持的槽位数，结果写入 config_out。
    // config_out 必须有效；num_brps 是执行断点槽位数，num_wrps 是内存观察点槽位数。
    bool hwbp_get_config(paradise_bp_config *config_out)
        PARADISE_API_BINARY_NAME("p_c58599795c857381");

    // 读取 point_index 对应断点的记录，从 start_index 开始，最多取 capacity 条。
    // records 至少分配 capacity 项，capacity 范围是 1..256；count_out 返回实际条数。
    bool hwbp_get_records(uint32_t point_index, uint32_t start_index,
                          paradise_bp_record *records, uint32_t capacity,
                          uint32_t *count_out)
        PARADISE_API_BINARY_NAME("p_b81c434d45b91242");

    // 设置 point_index 对应断点中的第 record_index 条记录，record_index 范围是 0..255。
    // record 提供寄存器值和 mask；后续命中时，内核会按 mask 读取或改写寄存器。
    bool hwbp_set_record(uint32_t point_index, uint32_t record_index,
                         const paradise_bp_record *record)
        PARADISE_API_BINARY_NAME("p_36d69b7ad841f608");

    // 清空指定硬件断点的记录和命中计数；point_index=-1 时清空全部硬件断点的记录。
    bool hwbp_clear_records(int32_t point_index = -1)
        PARADISE_API_BINARY_NAME("p_e38de88cedf09b45");

    // 在当前目标进程中安装页表执行断点，point_count 范围是 1..16。
    // 各项 type 必须为 PARADISE_BP_EXECUTE，length 必须为 4；reserved 可选择一种坐标采集方式。
    bool ptebp_set(const paradise_bp_point_config *points, size_t point_count)
        PARADISE_API_BINARY_NAME("p_2c5eb42a308f8d47");
    // 移除驱动当前安装的全部页表执行断点。
    bool ptebp_remove()
        PARADISE_API_BINARY_NAME("p_d9c0aecb3e8c1144");

    // 查询页表断点配置并写入 config_out，num_brps 和 num_wrps 都返回 0。
    // 监控自动停止后，可以继续读取保留下来的记录；此时查询会返回空配置。
    bool ptebp_get_config(paradise_bp_config *config_out)
        PARADISE_API_BINARY_NAME("p_38c015a49bf6d0d3");
    // 读取 point_index 对应页表断点的记录，从 start_index 开始取。
    // records 至少分配 capacity 项，capacity 范围是 1..256；count_out 返回实际条数。
    bool ptebp_get_records(uint32_t point_index, uint32_t start_index,
                           paradise_bp_record *records, uint32_t capacity,
                           uint32_t *count_out)
        PARADISE_API_BINARY_NAME("p_ad5d834e2b0c8768");
    // 设置指定页表断点的记录，record_index 范围是 0..255。
    // record 中的 mask 和寄存器值会在后续命中时使用。
    bool ptebp_set_record(uint32_t point_index, uint32_t record_index,
                          const paradise_bp_record *record)
        PARADISE_API_BINARY_NAME("p_6c8663ed8676dbe0");
    // 清空指定页表断点的记录；point_index=-1 时清空全部页表断点的记录。
    bool ptebp_clear_records(int32_t point_index = -1)
        PARADISE_API_BINARY_NAME("p_129c73108eb0edc2");
    // 读取 sequence 大于 after_sequence 的坐标样本，第一次读取可把 after_sequence 设为 0。
    // samples 至少分配 capacity 项，capacity 范围是 1..2048；容量装不下本次结果时返回 false。
    // 成功后，count_out 返回条数，newest_sequence_out 返回最新序号，可用于下一次读取。
    // 使用前须在页表断点的 reserved 字段中启用一种坐标采集方式。
    bool ptebp_get_coord_samples(uint64_t after_sequence,
                                 paradise_ptebp_coord_sample *samples,
                                 uint32_t capacity, uint32_t *count_out,
                                 uint64_t *newest_sequence_out)
        PARADISE_API_BINARY_NAME("p_9612a176e4f4dc42");

    // 在目标进程中安装克隆页执行断点，point_count 范围是 1..16。
    // 地址必须按 4 字节对齐，type 填 PARADISE_BP_EXECUTE，length 填 4，reserved 填 0。
    // scope 以 initialize() 选中的线程为准：MAIN_THREAD 只选该线程，
    // OTHER_THREADS 选择同进程的其他线程，ALL_THREADS 选择同进程全部线程。
    bool clonebp_set(const paradise_bp_point_config *points,
                     size_t point_count)
        PARADISE_API_BINARY_NAME("p_033422eedb588a05");
    // 移除驱动当前安装的全部克隆页执行断点。
    bool clonebp_remove()
        PARADISE_API_BINARY_NAME("p_c4a54a36b4d3265d");
    // 查询克隆页断点配置并写入 config_out，num_brps 和 num_wrps 都返回 0。
    bool clonebp_get_config(paradise_bp_config *config_out)
        PARADISE_API_BINARY_NAME("p_d1438ddaec436aaa");
    // 读取 point_index 对应克隆页断点的记录，从 start_index 开始取。
    // records 至少分配 capacity 项，capacity 范围是 1..256；count_out 返回实际条数。
    bool clonebp_get_records(uint32_t point_index, uint32_t start_index,
                             paradise_bp_record *records,
                             uint32_t capacity, uint32_t *count_out)
        PARADISE_API_BINARY_NAME("p_ebdffe3e85919097");
    // 设置指定克隆页断点的记录，record_index 范围是 0..255。
    // record 中的 mask 和寄存器值会在后续命中时使用。
    bool clonebp_set_record(uint32_t point_index, uint32_t record_index,
                            const paradise_bp_record *record)
        PARADISE_API_BINARY_NAME("p_45f3f694fd7758ff");
    // 清空指定克隆页断点的记录；point_index=-1 时清空全部克隆页断点的记录。
    bool clonebp_clear_records(int32_t point_index = -1)
        PARADISE_API_BINARY_NAME("p_cb0d915d88ed87ae");

    // 通过 IPI 读取 tid 指定线程的通用寄存器现场，tid 必须大于 0，out 必须有效。
    // 成功返回 true 并填写 out；未取得用户态现场或调用失败时返回 false，忽略 out。
    bool ipi_read_regs(pid_t tid, paradise_ipi_regs *out)
        PARADISE_API_BINARY_NAME("p_9ad5bb98afdb8229");

    // 通过 IPI 读取 tid 指定线程的通用寄存器和浮点现场，tid 必须大于 0，out 必须有效。
    // 成功返回 true；未取得用户态现场、浮点采集不可用或调用失败时返回 false，忽略 out。
    // 驱动检测到系统支持 SVE 时，不提供浮点现场。
    bool ipi_read_fp_regs(pid_t tid, paradise_ipi_fp_regs *out)
        PARADISE_API_BINARY_NAME("p_c656a4977d1aa13f");

    // 通过 IPI 写入 tid 指定线程的一个通用寄存器，tid 必须大于 0。
    // reg_idx 范围是 0..30，对应 X0..X30；value 是要写入的 64 位值。
    // 返回 true 表示已确认写入；未取得用户态现场或调用失败时返回 false。
    bool ipi_write_reg(pid_t tid, uint32_t reg_idx, uint64_t value)
        PARADISE_API_BINARY_NAME("p_f009e3e59f0ed42b");

    // 通过 IPI 写入 tid 指定线程的一个 Q 寄存器，tid 必须大于 0。
    // reg_idx 范围是 0..31；value 指向 16 字节原始数据，格式与 paradise_ipi_fp_regs::q 相同。
    // 不修改其他寄存器、FPSR 或 FPCR。返回 true 表示已确认写入，未命中用户态现场时可重试。
    // 调用失败返回 false；无 FPSIMD 或系统支持 SVE 时 errno 为 EOPNOTSUPP。
    bool ipi_write_qreg(pid_t tid, uint32_t reg_idx, const uint8_t value[16])
        PARADISE_API_BINARY_NAME("p_8e9c4b7a12d603f5");

    // 通过 IPI 将 tid 指定线程的 PC 改为 target_pc，tid 必须大于 0。
    // target_pc 必须是 4 字节对齐的用户态地址。
    // 返回 true 表示已确认修改；未取得用户态现场或调用失败时返回 false。
    bool ipi_write_pc(pid_t tid, uint64_t target_pc)
        PARADISE_API_BINARY_NAME("p_9425a5b818f08c66");

    // 为当前连接启动 tid 指定线程的周期采样，tid 必须大于 0。
    // interval_us 单位为微秒，范围是 100..1000000，填 0 使用默认间隔。
    // jitter_pct 是间隔的随机抖动百分比，范围是 0..50；填 0 表示固定间隔。
    // max_samples 是可保留的快照数，范围是 1..PARADISE_IPI_SAMPLE_MAX_CAPACITY。
    // 成功启动会清空原有记录并重置统计；实际采样次数受目标线程运行状态和调度影响。
    // 目标线程退出后采样自动停止，已有记录仍可取走。
    bool ipi_sample_start(pid_t tid,
                         uint32_t interval_us = PARADISE_IPI_SAMPLE_DEFAULT_INTERVAL_US,
                         uint32_t jitter_pct = 0,
                         uint32_t max_samples = 256)
        PARADISE_API_BINARY_NAME("p_6e4e4b7c2c9221fa");

    // 停止当前连接的 IPI 采样并清空缓存；未启动或已经停止时也可以调用。
    bool ipi_sample_stop()
        PARADISE_API_BINARY_NAME("p_e06b8bd295b49792");

    // 从当前连接取走快照。out 至少分配 capacity 项，capacity 范围是 1..4096。
    // 返回条数；0 可能表示暂无数据或调用失败，需要区分时使用 ipi_sample_fetch_checked。
    // dropped 可以传 nullptr；成功时输出缓存覆盖丢弃数，已报告的数量不会重复返回，失败时清零。
    uint32_t ipi_sample_fetch(paradise_ipi_regs *out, uint32_t capacity,
                             uint32_t *dropped = nullptr)
        PARADISE_API_BINARY_NAME("p_2c8358fff698533b");

    // 从当前连接取走快照。out 至少分配 capacity 项，capacity 范围是 1..4096，fetched 必须有效。
    // 成功返回 true，*fetched 是 out 中的有效条数，可以为 0。
    // dropped 可传 nullptr，含义与 ipi_sample_fetch 相同。
    // 失败返回 false，fetched 和非空 dropped 指向的计数清零；忽略 out，错误原因通过 errno 获取。
    bool ipi_sample_fetch_checked(paradise_ipi_regs *out, uint32_t capacity,
                                 uint32_t *fetched, uint32_t *dropped = nullptr)
        PARADISE_API_BINARY_NAME("p_82bf26bdc3122e7e");

    // 查询当前连接的采样统计。out 必须有效，成功返回 true 后才能读取结果。
    // 失败返回 false，错误原因通过 errno 获取；驱动未提供统计接口时为 ENOTTY。
    bool ipi_sample_stats(paradise_ipi_sampler_stats *out)
        PARADISE_API_BINARY_NAME("p_e06d5e57100fbbe9");

    // 开始抓取 IPv4 UDP 收包。先用 initialize() 选择目标进程，再按该进程的 UID 筛选 Socket。
    // min_payload 是最短数据长度，小于这个长度的包会跳过；max_payload 是单包保存上限，超出部分会截断。
    // 两个长度的单位都是字节，传 0 时分别使用默认值 16 和 2048；最短长度不能超过保存上限。
    // 绑定、读取和停止都使用启动抓包的这个对象，其他连接操作活动会话会返回 EBUSY。
    bool udp_capture_init(uint16_t min_payload = 16,
                          uint16_t max_payload = PARADISE_UDP_MAX_PAYLOAD)
        PARADISE_API_BINARY_NAME("p_4d2b0327acf8619e");

    // 把抓包范围缩小到目标进程的一个 UDP Socket，target_fd 填目标进程中的文件描述符编号。
    // 调用前先开始抓包；result_out 可以传 nullptr，也可以用来接收会话编号和绑定时间。
    // 换绑会丢弃队列里的包；重复绑定同一个 Socket 会保留队列。
    // 目标进程或 Socket 验证失败时会停止当前抓包，并返回 false。
    bool udp_capture_bind_fd(int target_fd,
                             paradise_udp_bind_req *result_out = nullptr)
        PARADISE_API_BINARY_NAME("p_56d3cae1b2908f74");

    // 从队列取出已抓到的包。packets 至少分配 capacity 项，capacity 范围是 1..32。
    // 调用会立即返回；没有包时也返回 true，此时 result_out->out_count 为 0。
    // result_out 必须有效，会返回包数、累计计数、会话编号、读取时间和抓包状态。
    // 失败时返回 false 并清零 result_out，错误原因通过 errno 获取。
    bool udp_capture_read(paradise_udp_packet *packets, uint32_t capacity,
                          paradise_udp_read_req *result_out)
        PARADISE_API_BINARY_NAME("p_b6472f0d13a9e85c");

    // 停止抓包并丢弃队列里的包；这个对象停止抓包后可以重复调用。
    bool udp_capture_stop()
        PARADISE_API_BINARY_NAME("p_741ed8a9026cf3b5");

    // 从目标地址读取一个 T 类型的值。失败时返回 T{}，所以需要区分失败和零值时应使用带 buffer 的 read。
    template <typename T>
    T read(uintptr_t addr)
    {
        T res{};
        if (this->read(addr, &res, sizeof(T)))
            return res;
        return {};
    }

    // 把 value 写入目标进程的 addr 地址，写入长度是 sizeof(T)，返回值表示是否成功。
    template <typename T>
    bool write(uintptr_t addr, T value)
    {
        return this->write(addr, &value, sizeof(T));
    }
};

#undef PARADISE_API_BINARY_NAME

#endif
