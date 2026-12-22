#include <stdint.h>
#define SMBHSTCFG_HST_EN 0
#define SMBHSTCFG_I2C_EN 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t priv__original_hstcfg;
  int64_t priv__pci_dev;
} St_i801_setup_hstcfg;
St_i801_setup_hstcfg i801_setup_hstcfg(St_i801_setup_hstcfg s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_priv__original_hstcfg, int64_t in_priv__pci_dev) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_hstcfg_v0_0 = in_priv__original_hstcfg; int64_t lv_hstcfg_v1_1 = ((lv_hstcfg_v0_0) & (~SMBHSTCFG_I2C_EN)); int64_t lv_hstcfg_v2_2 = ((lv_hstcfg_v1_1) | (SMBHSTCFG_HST_EN));  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
