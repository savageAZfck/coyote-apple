#include <stdint.h>
#define USB_PORT_STAT_ENABLE 0
#define USB_PORT_STAT_LOW_SPEED 0
#define USB_PORT_STAT_RESET 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t hcd__port_status;
  int64_t hcd__todo;
  int64_t hcd__spi_thread;
} St_max3421_reset_port;
St_max3421_reset_port max3421_reset_port(St_max3421_reset_port s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_hcd__port_status, int64_t in_hcd__todo, int64_t in_hcd__spi_thread) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; s.hcd__port_status ^= ((((in_hcd__port_status) & (~(USB_PORT_STAT_ENABLE |
				      USB_PORT_STAT_LOW_SPEED)))) ^ in_hcd__port_status); s.hcd__port_status ^= ((((in_hcd__port_status) | (USB_PORT_STAT_RESET))) ^ in_hcd__port_status); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);
  return s;
}
