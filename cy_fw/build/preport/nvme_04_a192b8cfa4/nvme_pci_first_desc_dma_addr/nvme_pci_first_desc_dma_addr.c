#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t cmd;
  int64_t cmd__common;
  int64_t ext_ret_0;
} St_nvme_pci_first_desc_dma_addr;
St_nvme_pci_first_desc_dma_addr nvme_pci_first_desc_dma_addr(St_nvme_pci_first_desc_dma_addr s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_cmd, int64_t in_cmd__common, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

if (in_ext_ret_0) { s.ret ^= ((((in_cmd__common.dptr.sgl.addr))) ^ in_ret); } else { s.ret ^= ((((in_cmd__common.dptr.prp2))) ^ in_ret); }
  return s;
}
