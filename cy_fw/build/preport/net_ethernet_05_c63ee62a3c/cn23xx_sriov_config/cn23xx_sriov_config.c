#include <stdint.h>
#define CN23XX_MAX_RINGS_PER_PF 0
#define CN23XX_MAX_RINGS_PER_PF_PASS_1_0 0
#define CN23XX_MAX_RINGS_PER_PF_PASS_1_1 0
#define CN23XX_MAX_VFS_PER_PF 0
#define CN23XX_MAX_VFS_PER_PF_PASS_1_0 0
#define CN23XX_MAX_VFS_PER_PF_PASS_1_1 0
#define CONFIG_PCI_IOV 0
#define OCTEON_CN23XX_REV_1_0 0
#define OCTEON_CN23XX_REV_1_1 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t oct__conf;
  int64_t oct;
  int64_t oct__rev_id;
  int64_t oct__sriov_info;
  int64_t oct__pci_dev__dev;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_cn23xx_sriov_config;
St_cn23xx_sriov_config cn23xx_sriov_config(St_cn23xx_sriov_config s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_oct__conf, int64_t in_oct, int64_t in_oct__rev_id, int64_t in_oct__sriov_info, int64_t in_oct__pci_dev__dev, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_max_rings_v0_0 = 0; int64_t lv_total_rings_v0_1 = 0; int64_t lv_max_vfs_v0_2 = 0; int64_t lv_rings_per_vf_v0_3 = 0; int64_t lv_pf_srn_v0_4 = 0; int64_t lv_num_pf_rings_v0_5 = 0; int64_t lv_max_possible_vfs_v0_6 = 0;  s.oct__conf ^= ((((struct octeon_config *)in_log_seq = in_log_seq + 1)) ^ in_oct__conf); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (((in_oct__rev_id) == (OCTEON_CN23XX_REV_1_0))) {int64_t lv_max_rings_v1_7 = (CN23XX_MAX_RINGS_PER_PF_PASS_1_0); int64_t lv_max_possible_vfs_v1_8 = (CN23XX_MAX_VFS_PER_PF_PASS_1_0);   } else { if (((in_oct__rev_id) == (OCTEON_CN23XX_REV_1_1))) {int64_t lv_max_rings_v2_9 = (CN23XX_MAX_RINGS_PER_PF_PASS_1_1); int64_t lv_max_possible_vfs_v2_10 = (CN23XX_MAX_VFS_PER_PF_PASS_1_1);   } else {int64_t lv_max_rings_v3_11 = (CN23XX_MAX_RINGS_PER_PF); int64_t lv_max_possible_vfs_v3_12 = (CN23XX_MAX_VFS_PER_PF);   } } if (in_oct__sriov_info.lv_num_pf_rings_v0_5) {int64_t lv_num_pf_rings_v1_13 = (in_oct__sriov_info.lv_num_pf_rings_v0_5);   } else {int64_t lv_num_pf_rings_v2_14 = (in_ext_ret_0);   } #ifdef CONFIG_PCI_IOV
	lv_max_vfs_v0_2 = in_ext_ret_1;int64_t lv_rings_per_vf_v1_15 = (1);  #else
	lv_max_vfs_v0_2 = 0;int64_t lv_rings_per_vf_v2_16 = (0);  #endif

	lv_total_rings_v0_1 = lv_num_pf_rings_v2_14 + lv_max_vfs_v0_2;int64_t lv_pf_srn_v1_17 = (lv_total_rings_v0_1 - lv_num_pf_rings_v2_14);  in_oct__sriov_info.trs = lv_total_rings_v0_1; in_oct__sriov_info.lv_max_vfs_v0_2 = lv_max_vfs_v0_2; in_oct__sriov_info.lv_rings_per_vf_v2_16 = lv_rings_per_vf_v2_16; in_oct__sriov_info.lv_pf_srn_v1_17 = lv_pf_srn_v1_17; in_oct__sriov_info.lv_num_pf_rings_v2_14 = lv_num_pf_rings_v2_14; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); in_oct__sriov_info.sriov_enabled = 0; s.ret ^= (((0)) ^ in_ret);
  return s;
}
