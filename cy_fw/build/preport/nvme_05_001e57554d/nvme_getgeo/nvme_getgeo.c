#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t geo__heads;
  int64_t geo__sectors;
  int64_t geo__cylinders;
  int64_t disk;
  int64_t ext_ret_0;
} St_nvme_getgeo;
St_nvme_getgeo nvme_getgeo(St_nvme_getgeo s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_geo__heads, int64_t in_geo__sectors, int64_t in_geo__cylinders, int64_t in_disk, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.geo__heads ^= (((1 << 6)) ^ in_geo__heads); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.geo__sectors ^= (((1 << 5)) ^ in_geo__sectors); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.geo__cylinders ^= (((in_ext_ret_0 >> 11)) ^ in_geo__cylinders); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.ret ^= (((0)) ^ in_ret);
  return s;
}
