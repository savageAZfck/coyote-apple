#include <stdint.h>
#define HCD_USB2 0
#define USB_SPEED_FULL 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t hcd__self;
  int64_t hcd__speed;
  int64_t root_hub__speed;
  int64_t hcd__todo;
  int64_t hcd__spi_thread;
} St_max3421_reset;
St_max3421_reset max3421_reset(St_max3421_reset s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_hcd__self, int64_t in_hcd__speed, int64_t in_root_hub__speed, int64_t in_hcd__todo, int64_t in_hcd__spi_thread) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; in_hcd__self.sg_tablesize = 0; s.hcd__speed ^= (((HCD_USB2)) ^ in_hcd__speed); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); in_hcd__self.s.root_hub__speed ^= (((USB_SPEED_FULL)) ^ in_root_hub__speed); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);
  return s;
}
