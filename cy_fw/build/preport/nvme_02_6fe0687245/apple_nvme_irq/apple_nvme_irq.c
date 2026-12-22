#include <stdint.h>
#define IRQ_HANDLED 0
#define IRQ_NONE 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t data__lock;
  int64_t data__ioq;
  int64_t data__adminq;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
} St_apple_nvme_irq;
St_apple_nvme_irq apple_nvme_irq(St_apple_nvme_irq s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_data__lock, int64_t in_data__ioq, int64_t in_data__adminq, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t irq) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

;int64_t lv_handled_v0_0 = 0; int64_t lv_flags_v0_1 = 0;  s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (in_ext_ret_0) {int64_t lv_handled_v1_2 = (1);   } else { s.ret ^= (((in_ret)) ^ in_ret); } if (in_ext_ret_1) {int64_t lv_handled_v2_3 = (1);   } else { s.ret ^= (((in_ret)) ^ in_ret); } s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (lv_handled_v2_3) { s.ret ^= (((IRQ_HANDLED)) ^ in_ret); } else { s.ret ^= (((IRQ_NONE)) ^ in_ret); }
  return s;
}
