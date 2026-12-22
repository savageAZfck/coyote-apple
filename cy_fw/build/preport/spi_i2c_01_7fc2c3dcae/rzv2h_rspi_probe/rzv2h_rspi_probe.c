#include <stdint.h>
#define ENOMEM 0
#define EPROBE_DEFER 0
#define RSPI_MAX_SPEED_HZ 0
#define SPI_CONTROLLER_MUST_RX 0
#define SPI_CONTROLLER_MUST_TX 0
#define SPI_CPHA 0
#define SPI_CPOL 0
#define SPI_CS_HIGH 0
#define SPI_LOOP 0
#define SPI_LSB_FIRST 0
typedef struct {
  int64_t barrier_seq;
  int64_t doorbell_seq;
  int64_t desc_seq;
  int64_t log_seq;
  int64_t ret;
  int64_t pdev__dev;
  int64_t pdev;
  int64_t rspi__controller;
  int64_t rspi__pdev;
  int64_t rspi__info;
  int64_t rspi__base;
  int64_t rspi__info__num_clks;
  int64_t rspi__info__tclk_name;
  int64_t rspi__tclk;
  int64_t clk;
  int64_t rspi__info__find_pclk_rate;
  int64_t rspi__pclk;
  int64_t rspi__irq_rx;
  int64_t rspi__wait;
  int64_t controller__mode_bits;
  int64_t controller__flags;
  int64_t controller__bits_per_word_mask;
  int64_t controller__prepare_message;
  int64_t controller__unprepare_message;
  int64_t controller__num_chipselect;
  int64_t controller__transfer_one;
  int64_t controller__can_dma;
  int64_t controller__min_speed_hz;
  int64_t controller__max_speed_hz;
  int64_t controller__dma_tx;
  int64_t controller__dma_rx;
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
  int64_t ext_ret_10;
  int64_t ext_ret_11;
  int64_t ext_ret_12;
  int64_t ext_ret_13;
  int64_t ext_ret_14;
  int64_t ext_ret_15;
  int64_t ext_ret_16;
  int64_t ext_ret_17;
  int64_t ext_ret_18;
  int64_t ext_ret_19;
} St_rzv2h_rspi_probe;
St_rzv2h_rspi_probe rzv2h_rspi_probe(St_rzv2h_rspi_probe s, int64_t in_barrier_seq, int64_t in_doorbell_seq, int64_t in_desc_seq, int64_t in_log_seq, int64_t in_ret, int64_t in_pdev__dev, int64_t in_pdev, int64_t in_rspi__controller, int64_t in_rspi__pdev, int64_t in_rspi__info, int64_t in_rspi__base, int64_t in_rspi__info__num_clks, int64_t in_rspi__info__tclk_name, int64_t in_rspi__tclk, int64_t in_clk, int64_t in_rspi__info__find_pclk_rate, int64_t in_rspi__pclk, int64_t in_rspi__irq_rx, int64_t in_rspi__wait, int64_t in_controller__mode_bits, int64_t in_controller__flags, int64_t in_controller__bits_per_word_mask, int64_t in_controller__prepare_message, int64_t in_controller__unprepare_message, int64_t in_controller__num_chipselect, int64_t in_controller__transfer_one, int64_t in_controller__can_dma, int64_t in_controller__min_speed_hz, int64_t in_controller__max_speed_hz, int64_t in_controller__dma_tx, int64_t in_controller__dma_rx, int64_t in_ext_ret_0, int64_t in_ext_ret_1, int64_t in_ext_ret_2, int64_t in_ext_ret_3, int64_t in_ext_ret_4, int64_t in_ext_ret_5, int64_t in_ext_ret_6, int64_t in_ext_ret_7, int64_t in_ext_ret_8, int64_t in_ext_ret_9, int64_t in_ext_ret_10, int64_t in_ext_ret_11, int64_t in_ext_ret_12, int64_t in_ext_ret_13, int64_t in_ext_ret_14, int64_t in_ext_ret_15, int64_t in_ext_ret_16, int64_t in_ext_ret_17, int64_t in_ext_ret_18, int64_t in_ext_ret_19) {
  s.barrier_seq ^= (((0)) ^ in_barrier_seq); s.doorbell_seq ^= (((0)) ^ in_doorbell_seq); s.desc_seq ^= (((0)) ^ in_desc_seq); s.log_seq ^= (((0)) ^ in_log_seq); s.ret ^= (((0)) ^ in_ret);

; ; ; ; ;int64_t lv_tclk_rate_v0_0 = 0;  int64_t ret, i; controller = in_ext_ret_0; if (!controller) { s.ret ^= (((-ENOMEM)) ^ in_ret); } else { rspi = in_ext_ret_1; s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.rspi__controller ^= (((controller)) ^ in_rspi__controller); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.rspi__pdev ^= (((in_pdev)) ^ in_rspi__pdev); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.rspi__info ^= (((in_ext_ret_2)) ^ in_rspi__info); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.rspi__base ^= (((in_ext_ret_3)) ^ in_rspi__base); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (((in_rspi__base) < 0)) { s.ret ^= ((((in_rspi__base))) ^ in_ret); } else { ret = in_ext_ret_4; if (ret != in_rspi__info__num_clks) { s.ret ^= (((in_log_seq = in_log_seq + 1)) ^ in_ret); } else { for(i = 0; i < in_rspi__info__num_clks; i++) {
		if(!in_ext_ret_5) {
			s.rspi__tclk ^= (((clks[i].in_clk)) ^ in_rspi__tclk); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);
		} else if(in_rspi__info__find_pclk_rate &&
			   !in_ext_ret_6) {
			s.rspi__pclk ^= (((clks[i].in_clk)) ^ in_rspi__pclk); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);
		}
	} if (!in_rspi__tclk) { s.ret ^= (((in_log_seq = in_log_seq + 1)) ^ in_ret); } else { reset = in_ext_ret_7; if (((reset) < 0)) { s.ret ^= (((in_log_seq = in_log_seq + 1)) ^ in_ret); } else { reset = in_ext_ret_8; if (((reset) < 0)) { s.ret ^= (((in_log_seq = in_log_seq + 1)) ^ in_ret); } else { s.rspi__irq_rx ^= (((in_ext_ret_9)) ^ in_rspi__irq_rx); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (in_rspi__irq_rx < 0) { s.ret ^= (((in_log_seq = in_log_seq + 1)) ^ in_ret); } else { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); ret = in_ext_ret_11; if (ret) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq); s.ret ^= (((ret)) ^ in_ret); } else { s.controller__mode_bits ^= (((SPI_CPHA | SPI_CPOL | SPI_CS_HIGH |
				SPI_LSB_FIRST | SPI_LOOP)) ^ in_controller__mode_bits); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.controller__flags ^= (((SPI_CONTROLLER_MUST_RX | SPI_CONTROLLER_MUST_TX)) ^ in_controller__flags); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.controller__bits_per_word_mask ^= (((in_ext_ret_12)) ^ in_controller__bits_per_word_mask); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.controller__prepare_message ^= (((rzv2h_rspi_prepare_message)) ^ in_controller__prepare_message); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.controller__unprepare_message ^= (((rzv2h_rspi_unprepare_message)) ^ in_controller__unprepare_message); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.controller__num_chipselect ^= (((4)) ^ in_controller__num_chipselect); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.controller__transfer_one ^= (((rzv2h_rspi_transfer_one)) ^ in_controller__transfer_one); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.controller__can_dma ^= (((rzv2h_rspi_can_dma)) ^ in_controller__can_dma); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq);int64_t lv_tclk_rate_v1_1 = (in_ext_ret_13);  if (lv_tclk_rate_v1_1 < 0) { s.ret ^= (((lv_tclk_rate_v1_1)) ^ in_ret); } else { s.controller__min_speed_hz ^= (((in_ext_ret_14)) ^ in_controller__min_speed_hz); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.controller__max_speed_hz ^= (((RSPI_MAX_SPEED_HZ)) ^ in_controller__max_speed_hz); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.controller__dma_tx ^= (((in_ext_ret_15)) ^ in_controller__dma_tx); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (((in_controller__dma_tx) < 0)) { ret = in_ext_ret_16; if (ret == -EPROBE_DEFER) { s.ret ^= (((ret)) ^ in_ret); } else { s.controller__dma_tx ^= (((0)) ^ in_controller__dma_tx); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); s.controller__dma_rx ^= (((in_ext_ret_17)) ^ in_controller__dma_rx); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (((in_controller__dma_rx) < 0)) { ret = in_ext_ret_18; if (ret == -EPROBE_DEFER) { s.ret ^= (((ret)) ^ in_ret); } else { s.controller__dma_rx ^= (((0)) ^ in_controller__dma_rx); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); ret = in_ext_ret_19; if (ret) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((ret)) ^ in_ret); } } else { ret = in_ext_ret_19; if (ret) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((ret)) ^ in_ret); } } } else { s.controller__dma_rx ^= (((in_ext_ret_17)) ^ in_controller__dma_rx); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); if (((in_controller__dma_rx) < 0)) { ret = in_ext_ret_18; if (ret == -EPROBE_DEFER) { s.ret ^= (((ret)) ^ in_ret); } else { s.controller__dma_rx ^= (((0)) ^ in_controller__dma_rx); s.desc_seq ^= (((in_desc_seq + 1)) ^ in_desc_seq); ret = in_ext_ret_19; if (ret) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((ret)) ^ in_ret); } } else { ret = in_ext_ret_19; if (ret) { s.log_seq ^= (((in_log_seq + 1)) ^ in_log_seq);  } else { s.ret ^= (((in_ret)) ^ in_ret); } s.ret ^= (((ret)) ^ in_ret); } } } } } } } } } } }
  return s;
}
