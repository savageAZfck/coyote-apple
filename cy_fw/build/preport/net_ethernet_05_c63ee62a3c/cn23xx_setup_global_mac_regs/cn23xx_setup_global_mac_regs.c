#include <stdint.h>
#define CN23XX_MAX_RINGS_PER_PF 0
#define CN23XX_MAX_RINGS_PER_PF_PASS_1_1 0
#define CN23XX_PKT_MAC_CTL_RINFO_NVFS_BIT_POS 0
#define CN23XX_PKT_MAC_CTL_RINFO_RPVF_BIT_POS 0
#define CN23XX_PKT_MAC_CTL_RINFO_TRS_BIT_POS 0
#define OCTEON_CN23XX_REV_1_1 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t oct__pcie_port;
  int64_t oct__pf_num;
  int64_t oct__pci_dev__dev;
  int64_t oct;
  int64_t oct__rev_id;
  int64_t oct__sriov_info;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_cn23xx_setup_global_mac_regs;
St_cn23xx_setup_global_mac_regs cn23xx_setup_global_mac_regs(St_cn23xx_setup_global_mac_regs s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_oct__pcie_port, int64_t in_oct__pf_num, int64_t in_oct__pci_dev__dev, int64_t in_oct, int64_t in_oct__rev_id, int64_t in_oct__sriov_info, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_mac_no_v0_0 = in_oct__pcie_port; int64_t lv_pf_num_v0_1 = in_oct__pf_num; int64_t lv_reg_val_v0_2 = 0; int64_t lv_temp_v0_3 = 0;  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_reg_val_v1_4 = (in_ext_ret_1);  if (in_oct__rev_id == OCTEON_CN23XX_REV_1_1) {int64_t lv_reg_val_v2_5 = (lv_pf_num_v0_1 * CN23XX_MAX_RINGS_PER_PF_PASS_1_1);   } else {int64_t lv_reg_val_v3_6 = (lv_pf_num_v0_1 * CN23XX_MAX_RINGS_PER_PF);   }int64_t lv_reg_val_v4_7 = (lv_reg_val_v3_6 |
		  (in_oct__sriov_info.trs << CN23XX_PKT_MAC_CTL_RINFO_TRS_BIT_POS)); int64_t lv_temp_v1_8 = (in_oct__sriov_info.rings_per_vf & 0xff); int64_t lv_reg_val_v5_9 = ((lv_reg_val_v4_7) | ((lv_temp_v1_8 << CN23XX_PKT_MAC_CTL_RINFO_RPVF_BIT_POS))); int64_t lv_temp_v2_10 = (in_oct__sriov_info.max_vfs & 0xff); int64_t lv_reg_val_v6_11 = ((lv_reg_val_v5_9) | ((lv_temp_v2_10 << CN23XX_PKT_MAC_CTL_RINFO_NVFS_BIT_POS)));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
