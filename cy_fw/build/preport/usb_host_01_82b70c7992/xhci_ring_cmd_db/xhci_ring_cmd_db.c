#include <stdint.h>
#define CMD_RING_STATE_RUNNING 0
#define DB_VALUE_HOST 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t xhci__cmd_ring_state;
  int64_t xhci;
  int64_t xhci__dba__doorbell;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
  int64_t mmio_in_0;
} St_xhci_ring_cmd_db;
St_xhci_ring_cmd_db xhci_ring_cmd_db(St_xhci_ring_cmd_db s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_xhci__cmd_ring_state, int64_t in_xhci, int64_t in_xhci__dba__doorbell, int64_t in_mmio_out_0, int64_t in_mmio_addr_0, int64_t in_mmio_in_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

if (!(in_xhci__cmd_ring_state & CMD_RING_STATE_RUNNING)) { s.ret ^= (((0)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.mmio_out_0 ^= (((DB_VALUE_HOST)) ^ in_mmio_out_0); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); in_mmio_in_0;  }
  return s;
}
