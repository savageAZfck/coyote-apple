#include <stdint.h>
#define CN23XX_PCIE_SRIOV_FDL_BIT_POS 0
#define CN23XX_PCIE_SRIOV_FDL_MASK 0
#define CN23XX_PKT_INPUT_CTL_PF_NUM_MASK 0
#define CN23XX_PKT_INPUT_CTL_PF_NUM_POS 0
#define CN23XX_PKT_MAC_CTL_RINFO_TRS_BIT_POS 0
#define EINVAL 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t oct__pci_dev;
  int64_t oct__pf_num;
  int64_t oct;
  int64_t oct__pci_dev__dev;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
  int64_t ext_ret_5;
} St_cn23xx_get_pf_num;
St_cn23xx_get_pf_num cn23xx_get_pf_num(St_cn23xx_get_pf_num s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_oct__pci_dev, int64_t in_oct__pf_num, int64_t in_oct, int64_t in_oct__pci_dev__dev, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4, int64_t in_ext_ret_5) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_fdl_bit_v0_0 = 0; int64_t lv_pkt0_in_ctl_v0_1 = 0; int64_t lv_d64_v0_2 = 0;  int64_t lv_pfnum_v0_3, lv_mac_v0_4, lv_trs_v0_5, ret; ret = 0; if (in_ext_ret_0 == 0) { s.oct__pf_num ^= (((((lv_fdl_bit_v0_0 >> CN23XX_PCIE_SRIOV_FDL_BIT_POS) &
			       CN23XX_PCIE_SRIOV_FDL_MASK))) ^ in_oct__pf_num); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);  } else { ret = -EINVAL;int64_t lv_pkt0_in_ctl_v1_6 = (in_ext_ret_2); int64_t lv_pfnum_v1_7 = ((lv_pkt0_in_ctl_v1_6 >> CN23XX_PKT_INPUT_CTL_PF_NUM_POS) &
			CN23XX_PKT_INPUT_CTL_PF_NUM_MASK); int64_t lv_mac_v1_8 = ((in_ext_ret_3) & 0xff); int64_t lv_d64_v1_9 = (in_ext_ret_5); int64_t lv_trs_v1_10 = ((int64_t)(lv_d64_v1_9 >> CN23XX_PKT_MAC_CTL_RINFO_TRS_BIT_POS) & 0xff);  if (lv_trs_v1_10 == 1) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.oct__pf_num ^= (((lv_pfnum_v1_7)) ^ in_oct__pf_num); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); ret = 0;  } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } } s.ret ^= (((ret)) ^ in_ret);
  return s;
}
