#include <stdint.h>
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t txq__tx_db;
  int64_t txq__doorbell_addr;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
} St_qede_update_tx_producer;
St_qede_update_tx_producer qede_update_tx_producer(St_qede_update_tx_producer s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_txq__tx_db, int64_t in_txq__doorbell_addr, int64_t in_mmio_out_0, int64_t in_mmio_addr_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

s.barrier_seq ^= (((in_barrier_seq + 1)) ^ in_barrier_seq); s.barrier_seq ^= (((in_barrier_seq + 1)) ^ in_barrier_seq); s.mmio_out_0 ^= (((in_txq__tx_db.raw)) ^ in_mmio_out_0); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.barrier_seq ^= (((in_barrier_seq + 1)) ^ in_barrier_seq); 
  return s;
}
