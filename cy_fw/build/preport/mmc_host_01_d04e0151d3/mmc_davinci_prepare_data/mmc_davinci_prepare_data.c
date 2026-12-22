#include <stdint.h>
#define DAVINCI_MMC_DATADIR_NONE 0
#define DAVINCI_MMC_DATADIR_READ 0
#define DAVINCI_MMC_DATADIR_WRITE 0
#define MMCFIFOCTL_FIFODIR_RD 0
#define MMCFIFOCTL_FIFODIR_WR 0
#define MMCFIFOCTL_FIFOLEV 0
#define MMCFIFOCTL_FIFORST 0
#define MMC_CTLR_VERSION_2 0
#define MMC_DATA_WRITE 0
#define SG_MITER_ATOMIC 0
#define SG_MITER_FROM_SG 0
#define SG_MITER_TO_SG 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t host__version;
  int64_t host__data;
  int64_t req;
  int64_t host__data_dir;
  int64_t host__base;
  int64_t host__mmc;
  int64_t req__flags;
  int64_t req__blocks;
  int64_t req__blksz;
  int64_t req__timeout_clks;
  int64_t req__timeout_ns;
  int64_t host__ns_in_one_cycle;
  int64_t host__bytes_left;
  int64_t host__use_dma;
  int64_t host;
  int64_t host__sg_len;
  int64_t req__sg_len;
  int64_t host__sg_miter;
  int64_t req__sg;
  int64_t mmio_out_0;
  int64_t mmio_addr_0;
  int64_t mmio_out_1;
  int64_t mmio_addr_1;
  int64_t mmio_out_2;
  int64_t mmio_addr_2;
  int64_t mmio_out_3;
  int64_t mmio_addr_3;
  int64_t mmio_out_4;
  int64_t mmio_addr_4;
  int64_t mmio_out_5;
  int64_t mmio_addr_5;
  int64_t mmio_out_6;
  int64_t mmio_addr_6;
  int64_t mmio_out_7;
  int64_t mmio_addr_7;
  int64_t mmio_out_8;
  int64_t mmio_addr_8;
  int64_t ext_ret_0;
} St_mmc_davinci_prepare_data;
St_mmc_davinci_prepare_data mmc_davinci_prepare_data(St_mmc_davinci_prepare_data s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_host__version, int64_t in_host__data, int64_t in_req, int64_t in_host__data_dir, int64_t in_host__base, int64_t in_host__mmc, int64_t in_req__flags, int64_t in_req__blocks, int64_t in_req__blksz, int64_t in_req__timeout_clks, int64_t in_req__timeout_ns, int64_t in_host__ns_in_one_cycle, int64_t in_host__bytes_left, int64_t in_host__use_dma, int64_t in_host, int64_t in_host__sg_len, int64_t in_req__sg_len, int64_t in_host__sg_miter, int64_t in_req__sg, int64_t in_mmio_out_0, int64_t in_mmio_addr_0, int64_t in_mmio_out_1, int64_t in_mmio_addr_1, int64_t in_mmio_out_2, int64_t in_mmio_addr_2, int64_t in_mmio_out_3, int64_t in_mmio_addr_3, int64_t in_mmio_out_4, int64_t in_mmio_addr_4, int64_t in_mmio_out_5, int64_t in_mmio_addr_5, int64_t in_mmio_out_6, int64_t in_mmio_addr_6, int64_t in_mmio_out_7, int64_t in_mmio_addr_7, int64_t in_mmio_out_8, int64_t in_mmio_addr_8, int64_t in_ext_ret_0) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

int64_t lv_fifo_lev_v0_0 = (rw_threshold == 32) ? MMCFIFOCTL_FIFOLEV : 0; int64_t lv_timeout_v0_1 = 0;  ;int64_t lv_flags_v0_2 = SG_MITER_ATOMIC;  if (in_host__version == MMC_CTLR_VERSION_2) {int64_t lv_fifo_lev_v1_3 = ((rw_threshold == 64) ? MMCFIFOCTL_FIFOLEV : 0);   } else { s.ret ^= (((in_ret)) ^ in_ret); } s.host__data ^= (((in_req)) ^ in_host__data); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (in_req == 0) { s.host__data_dir ^= (((DAVINCI_MMC_DATADIR_NONE)) ^ in_host__data_dir); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.mmio_out_0 ^= (((0)) ^ in_mmio_out_0); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.mmio_out_1 ^= (((0)) ^ in_mmio_out_1); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.ret ^= (((0)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);int64_t lv_timeout_v1_4 = (in_req__timeout_clks +
		(in_req__timeout_ns / in_host__ns_in_one_cycle));  if (lv_timeout_v1_4 > 0xffff) {int64_t lv_timeout_v2_5 = (0xffff);   } else { s.ret ^= (((in_ret)) ^ in_ret); } s.mmio_out_2 ^= (((lv_timeout_v2_5)) ^ in_mmio_out_2); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.mmio_out_3 ^= (((in_req__blocks)) ^ in_mmio_out_3); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.mmio_out_4 ^= (((in_req__blksz)) ^ in_mmio_out_4); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); if (in_req__flags & MMC_DATA_WRITE) {int64_t lv_flags_v1_6 = ((lv_flags_v0_2) | (SG_MITER_FROM_SG));  s.host__data_dir ^= (((DAVINCI_MMC_DATADIR_WRITE)) ^ in_host__data_dir); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.mmio_out_5 ^= (((lv_fifo_lev_v1_3 | MMCFIFOCTL_FIFODIR_WR | MMCFIFOCTL_FIFORST)) ^ in_mmio_out_5); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.mmio_out_6 ^= (((lv_fifo_lev_v1_3 | MMCFIFOCTL_FIFODIR_WR)) ^ in_mmio_out_6); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq);  } else {int64_t lv_flags_v2_7 = ((lv_flags_v1_6) | (SG_MITER_TO_SG));  s.host__data_dir ^= (((DAVINCI_MMC_DATADIR_READ)) ^ in_host__data_dir); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.mmio_out_7 ^= (((lv_fifo_lev_v1_3 | MMCFIFOCTL_FIFODIR_RD | MMCFIFOCTL_FIFORST)) ^ in_mmio_out_7); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq); s.mmio_out_8 ^= (((lv_fifo_lev_v1_3 | MMCFIFOCTL_FIFODIR_RD)) ^ in_mmio_out_8); s.doorbell_seq ^= (((in_doorbell_seq + 1)) ^ in_doorbell_seq);  } s.host__bytes_left ^= (((in_req__blocks * in_req__blksz)) ^ in_host__bytes_left); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (in_host__use_dma && (in_host__bytes_left & (rw_threshold - 1)) == 0
			&& in_ext_ret_0 == 0) { s.host__bytes_left ^= (((0)) ^ in_host__bytes_left);  } else { s.host__sg_len ^= (((in_req__sg_len)) ^ in_host__sg_len); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } }
  return s;
}
