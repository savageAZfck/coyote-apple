#include <stdint.h>
#define ETIMEDOUT 0
#define FLAG_IO_FIXED_1V8 0
#define PHY_CNFG_PAD_SN_MASK 0
#define PHY_CNFG_PAD_SP_MASK 0
#define PHY_CNFG_RSTN_DEASSERT 0
#define PHY_PAD_RXSEL_1V8 0
#define PHY_PAD_RXSEL_3V3 0
#define PHY_PAD_TXSLEW_CTRL_N_MASK 0
#define PHY_PAD_TXSLEW_CTRL_P_MASK 0
#define PHY_PAD_WEAKPULL_MASK 0
#define PHY_PAD_WEAKPULL_PULLDOWN 0
#define PHY_PAD_WEAKPULL_PULLUP 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t host;
  int64_t host__flags;
  int64_t host__mmc;
  int64_t ext_ret_0;
} St_dwcmshc_k230_phy_init;
St_dwcmshc_k230_phy_init dwcmshc_k230_phy_init(St_dwcmshc_k230_phy_init s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_host, int64_t in_host__flags, int64_t in_host__mmc, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ;int64_t lv_rxsel_v0_0 = 0; int64_t lv_val_v0_1 = 0; int64_t lv_reg_v0_2 = 0;  int64_t ret; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_rxsel_v1_3 = (in_host__flags & FLAG_IO_FIXED_1V8 ? PHY_PAD_RXSEL_1V8 : PHY_PAD_RXSEL_3V3); int64_t lv_val_v1_4 = (lv_rxsel_v1_3); int64_t lv_val_v2_5 = ((lv_val_v1_4) | (((PHY_PAD_TXSLEW_CTRL_P_k230) & (PHY_PAD_TXSLEW_CTRL_P_MASK) ))); int64_t lv_val_v3_6 = ((lv_val_v2_5) | (((PHY_PAD_TXSLEW_CTRL_N_k230) & (PHY_PAD_TXSLEW_CTRL_N_MASK) ))); int64_t lv_val_v4_7 = ((lv_val_v3_6) | (((PHY_PAD_WEAKPULL_PULLUP) & (PHY_PAD_WEAKPULL_MASK) )));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_val_v5_8 = (lv_rxsel_v1_3); int64_t lv_val_v6_9 = ((lv_val_v5_8) | (((PHY_PAD_TXSLEW_CTRL_P_k230) & (PHY_PAD_TXSLEW_CTRL_P_MASK) ))); int64_t lv_val_v7_10 = ((lv_val_v6_9) | (((PHY_PAD_TXSLEW_CTRL_N_k230) & (PHY_PAD_TXSLEW_CTRL_N_MASK) )));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_val_v8_11 = (lv_rxsel_v1_3); int64_t lv_val_v9_12 = ((lv_val_v8_11) | (((PHY_PAD_WEAKPULL_PULLDOWN) & (PHY_PAD_WEAKPULL_MASK) ))); int64_t lv_val_v10_13 = ((lv_val_v9_12) | (((PHY_PAD_TXSLEW_CTRL_P_k230) & (PHY_PAD_TXSLEW_CTRL_P_MASK) ))); int64_t lv_val_v11_14 = ((lv_val_v10_13) | (((PHY_PAD_TXSLEW_CTRL_N_k230) & (PHY_PAD_TXSLEW_CTRL_N_MASK) )));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); ret = in_ext_ret_0; if (ret) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((-ETIMEDOUT)) ^ in_ret); } else {int64_t lv_reg_v1_15 = (((PHY_CNFG_PAD_SN_k230) & (PHY_CNFG_PAD_SN_MASK) ) |
	      ((PHY_CNFG_PAD_SP_k230) & (PHY_CNFG_PAD_SP_MASK) ));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_reg_v2_16 = ((lv_reg_v1_15) | (PHY_CNFG_RSTN_DEASSERT));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret); }
  return s;
}
