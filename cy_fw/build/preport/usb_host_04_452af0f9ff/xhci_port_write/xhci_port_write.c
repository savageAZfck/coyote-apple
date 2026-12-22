#include <stdint.h>
#define EFAULT 0
#define EINVAL 0
#define EPERM 0
#define HCC2_CTC 0
#define PORT_LINK_STROBE 0
#define PORT_PLS_MASK 0
#define XDEV_COMP_MODE 0
#define XDEV_RXDETECT 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t ubuf;
  int64_t file__hcc_params2;
  int64_t file__lock;
  int64_t file;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
} St_xhci_port_write;
St_xhci_port_write xhci_port_write(St_xhci_port_write s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_ubuf, int64_t in_file__hcc_params2, int64_t in_file__lock, int64_t in_file, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4, int64_t count) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; ; int64_t                    buf[32]; int64_t			portsc; int64_t		flags; if (in_ext_ret_1) { s.ret ^= (((-EFAULT)) ^ in_ret); } else { if (!in_ext_ret_2) { if (!(in_file__hcc_params2 & HCC2_CTC)) { s.ret ^= (((count)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); portsc = in_ext_ret_3; if ((portsc & PORT_PLS_MASK) != XDEV_RXDETECT) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((-EPERM)) ^ in_ret); } else { portsc = in_ext_ret_4; portsc &= ~PORT_PLS_MASK; portsc |= PORT_LINK_STROBE | XDEV_COMP_MODE; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((count)) ^ in_ret); } } } else { s.ret ^= (((-EINVAL)) ^ in_ret); } }
  return s;
}
