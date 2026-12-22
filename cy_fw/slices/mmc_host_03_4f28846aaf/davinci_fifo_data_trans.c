#include "davinci_fifo_data_trans_shim.h"
static void davinci_fifo_data_trans(struct mmc_davinci_host *host,
					unsigned int n)
{
	struct sg_mapping_iter *sgm = &host->sg_miter;
	u8 *p;
	unsigned int i;

	/*
	 * By adjusting sgm->consumed this will give a pointer to the
	 * current index into the sgm.
	 */
	if (!sg_miter_next(sgm)) {
		dev_err(mmc_dev(host->mmc), "ran out of sglist prematurely\n");
		return;
	}
	p = sgm->addr;

	if (n > sgm->length)
		n = sgm->length;

	/* NOTE:  we never transfer more than rw_threshold bytes
	 * to/from the fifo here; there's no I/O overlap.
	 * This also assumes that access width( i.e. ACCWD) is 4 bytes
	 */
	if (host->data_dir == DAVINCI_MMC_DATADIR_WRITE) {
		for (i = 0; i < (n >> 2); i++) {
			writel(*((u32 *)p), host->base + DAVINCI_MMCDXR);
			p = p + 4;
		}
		if (n & 3) {
			iowrite8_rep(host->base + DAVINCI_MMCDXR, p, (n & 3));
			p = p + (n & 3);
		}
	} else {
		for (i = 0; i < (n >> 2); i++) {
			*((u32 *)p) = readl(host->base + DAVINCI_MMCDRR);
			p  = p + 4;
		}
		if (n & 3) {
			ioread8_rep(host->base + DAVINCI_MMCDRR, p, (n & 3));
			p = p + (n & 3);
		}
	}

	sgm->consumed = n;
	host->bytes_left -= n;
}