#include <stdint.h>
#define IRQ_HANDLED 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t data__lock;
  int64_t data__suspended;
  int64_t data__dev;
} St_tegra_xusb_padctl_irq;
St_tegra_xusb_padctl_irq tegra_xusb_padctl_irq(St_tegra_xusb_padctl_irq s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_data__lock, int64_t in_data__suspended, int64_t in_data__dev, int64_t irq) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (in_data__suspended) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((IRQ_HANDLED)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((IRQ_HANDLED)) ^ in_ret); }
  return s;
}
