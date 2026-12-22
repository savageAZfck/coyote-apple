#include <stdint.h>
#define ENOMEM 0
#define NVME_REG_DBS 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t dev__bar_mapped_size;
  int64_t dev;
  int64_t dev__bar;
  int64_t dev__dbs;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
} St_nvme_remap_bar;
St_nvme_remap_bar nvme_remap_bar(St_nvme_remap_bar s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_dev__bar_mapped_size, int64_t in_dev, int64_t in_dev__bar, int64_t in_dev__dbs, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t size) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; if (size <= in_dev__bar_mapped_size) { s.ret ^= (((0)) ^ in_ret); } else { if (size > in_ext_ret_0) { s.ret ^= (((-ENOMEM)) ^ in_ret); } else { if (in_dev__bar) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.dev__bar ^= (((in_ext_ret_2)) ^ in_dev__bar); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (!in_dev__bar) { s.dev__bar_mapped_size ^= (((0)) ^ in_dev__bar_mapped_size); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((-ENOMEM)) ^ in_ret); } else { s.dev__bar_mapped_size ^= (((size)) ^ in_dev__bar_mapped_size); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.dev__dbs ^= (((in_dev__bar + NVME_REG_DBS)) ^ in_dev__dbs); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((0)) ^ in_ret); } } }
  return s;
}
