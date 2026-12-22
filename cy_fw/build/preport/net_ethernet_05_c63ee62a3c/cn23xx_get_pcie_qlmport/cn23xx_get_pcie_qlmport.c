#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t oct__pcie_port;
  int64_t oct;
  int64_t oct__pci_dev__dev;
  int64_t ext_ret_0;
} St_cn23xx_get_pcie_qlmport;
St_cn23xx_get_pcie_qlmport cn23xx_get_pcie_qlmport(St_cn23xx_get_pcie_qlmport s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_oct__pcie_port, int64_t in_oct, int64_t in_oct__pci_dev__dev, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.oct__pcie_port ^= ((((in_ext_ret_0) & 0xff)) ^ in_oct__pcie_port); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); 
  return s;
}
