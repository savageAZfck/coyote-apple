#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t t__max_open_zones;
  int64_t b__max_open_zones;
  int64_t t__max_active_zones;
  int64_t b__max_active_zones;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_nvme_stack_zone_resources;
St_nvme_stack_zone_resources nvme_stack_zone_resources(St_nvme_stack_zone_resources s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_t__max_open_zones, int64_t in_b__max_open_zones, int64_t in_t__max_active_zones, int64_t in_b__max_active_zones, int64_t in_ext_ret_0, int64_t in_ext_ret_1) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.t__max_open_zones ^= (((in_ext_ret_0)) ^ in_t__max_open_zones); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.t__max_active_zones ^= (((in_ext_ret_1)) ^ in_t__max_active_zones); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); 
  return s;
}
