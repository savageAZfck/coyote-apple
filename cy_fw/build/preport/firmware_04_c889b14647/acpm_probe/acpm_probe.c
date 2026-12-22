#include <stdint.h>
#define ENOMEM 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t pdev__dev;
  int64_t pdev__dev__of_node;
  int64_t acpm__sram_base;
  int64_t acpm__shmem;
  int64_t match_data__initdata_base;
  int64_t acpm__dev;
  int64_t pdev;
  int64_t match_data__acpm_clk_dev_name;
  int64_t ext_ret_0;
  int64_t ext_ret_1;
  int64_t ext_ret_2;
  int64_t ext_ret_3;
  int64_t ext_ret_4;
  int64_t ext_ret_5;
  int64_t ext_ret_6;
  int64_t ext_ret_7;
  int64_t ext_ret_8;
  int64_t ext_ret_9;
} St_acpm_probe;
St_acpm_probe acpm_probe(St_acpm_probe s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_pdev__dev, int64_t in_pdev__dev__of_node, int64_t in_acpm__sram_base, int64_t in_acpm__shmem, int64_t in_match_data__initdata_base, int64_t in_acpm__dev, int64_t in_pdev, int64_t in_match_data__acpm_clk_dev_name, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4, int64_t in_ext_ret_5, int64_t in_ext_ret_6, int64_t in_ext_ret_7, int64_t in_ext_ret_8, int64_t in_ext_ret_9) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; ; ; ;int64_t lv_size_v0_0 = 0;  struct resource res; int64_t ret; acpm = in_ext_ret_0; if (!acpm) { s.ret ^= (((-ENOMEM)) ^ in_ret); } else { shmem = in_ext_ret_1; ret = in_ext_ret_2; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); if (ret) { s.ret ^= (((in_log_seq = in_log_seq + 1)) ^ in_ret); } else {int64_t lv_size_v1_1 = (in_ext_ret_3);  s.acpm__sram_base ^= (((in_ext_ret_4)) ^ in_acpm__sram_base); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (!in_acpm__sram_base) { s.ret ^= (((in_log_seq = in_log_seq + 1)) ^ in_ret); } else { match_data = in_ext_ret_5; if (!match_data) { s.ret ^= (((in_log_seq = in_log_seq + 1)) ^ in_ret); } else { s.acpm__shmem ^= (((in_acpm__sram_base + in_match_data__initdata_base)) ^ in_acpm__shmem); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.acpm__dev ^= (((in_pdev__dev)) ^ in_acpm__dev); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); ret = in_ext_ret_6; if (ret) { s.ret ^= (((ret)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); acpm_clk_pdev = in_ext_ret_7; if (((acpm_clk_pdev) < 0)) { s.ret ^= (((in_log_seq = in_log_seq + 1)) ^ in_ret); } else { ret = in_ext_ret_8; if (ret) { s.ret ^= (((in_log_seq = in_log_seq + 1)) ^ in_ret); } else { s.ret ^= (((in_ext_ret_9)) ^ in_ret); } } } } } } }
  return s;
}
