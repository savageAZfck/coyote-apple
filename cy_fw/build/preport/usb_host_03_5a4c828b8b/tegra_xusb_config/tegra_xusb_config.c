#include <stdint.h>
#define IPFS_EN_FPCI 0
#define IPFS_IP_INT_MASK 0
#define XUSB_BASE2_ADDR_MASK 0
#define XUSB_BASE2_ADDR_SHIFT 0
#define XUSB_BASE_ADDR_MASK 0
#define XUSB_BASE_ADDR_SHIFT 0
#define XUSB_BUS_MASTER_EN 0
#define XUSB_IO_SPACE_EN 0
#define XUSB_MEM_SPACE_EN 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t tegra__hcd__rsrc_start;
  int64_t tegra__soc__has_ipfs;
  int64_t tegra;
  int64_t tegra__bar2;
  int64_t tegra__bar2__start;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
} St_tegra_xusb_config;
St_tegra_xusb_config tegra_xusb_config(St_tegra_xusb_config s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_tegra__hcd__rsrc_start, int64_t in_tegra__soc__has_ipfs, int64_t in_tegra, int64_t in_tegra__bar2, int64_t in_tegra__bar2__start, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_regs_v0_0 = in_tegra__hcd__rsrc_start; int64_t lv_value_v0_1 = 0;  if (in_tegra__soc__has_ipfs) {int64_t lv_value_v1_2 = (in_ext_ret_0); int64_t lv_value_v2_3 = ((lv_value_v1_2) | (IPFS_EN_FPCI));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); }int64_t lv_value_v3_4 = (in_ext_ret_1); int64_t lv_value_v4_5 = ((lv_value_v3_4) & (~(XUSB_BASE_ADDR_MASK << XUSB_BASE_ADDR_SHIFT))); int64_t lv_value_v5_6 = ((lv_value_v4_5) | (lv_regs_v0_0 & (XUSB_BASE_ADDR_MASK << XUSB_BASE_ADDR_SHIFT)));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (in_tegra__bar2) {int64_t lv_value_v6_7 = (in_ext_ret_2); int64_t lv_value_v7_8 = ((lv_value_v6_7) & (~(XUSB_BASE2_ADDR_MASK << XUSB_BASE2_ADDR_SHIFT))); int64_t lv_value_v8_9 = ((lv_value_v7_8) | (in_tegra__bar2__start &
			(XUSB_BASE2_ADDR_MASK << XUSB_BASE2_ADDR_SHIFT)));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_value_v9_10 = (in_ext_ret_3); int64_t lv_value_v10_11 = ((lv_value_v9_10) | (XUSB_IO_SPACE_EN | XUSB_MEM_SPACE_EN | XUSB_BUS_MASTER_EN));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (in_tegra__soc__has_ipfs) {int64_t lv_value_v11_12 = (in_ext_ret_4); int64_t lv_value_v12_13 = ((lv_value_v11_12) | (IPFS_IP_INT_MASK));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); }
  return s;
}
