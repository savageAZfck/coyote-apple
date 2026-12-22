#include "rz_dmac_chan_get_residue_shim.h"
static u32 rz_dmac_chan_get_residue(struct rz_dmac_chan *channel,
				    dma_cookie_t cookie)
{
	struct rz_dmac_desc *current_desc, *desc;
	enum dma_status status;
	u32 crla, crtb, i;

	/* Get current processing virtual descriptor */
	current_desc = list_first_entry(&channel->ld_active,
					struct rz_dmac_desc, node);
	if (!current_desc)
		return 0;

	/*
	 * If the cookie corresponds to a descriptor that has been completed
	 * there is no residue. The same check has already been performed by the
	 * caller but without holding the channel lock, so the descriptor could
	 * now be complete.
	 */
	status = dma_cookie_status(&channel->vc.chan, cookie, NULL);
	if (status == DMA_COMPLETE)
		return 0;

	/*
	 * If the cookie doesn't correspond to the currently processing virtual
	 * descriptor then the descriptor hasn't been processed yet, and the
	 * residue is equal to the full descriptor size. Also, a client driver
	 * is possible to call this function before rz_dmac_irq_handler_thread()
	 * runs. In this case, the running descriptor will be the next
	 * descriptor, and will appear in the done list. So, if the argument
	 * cookie matches the done list's cookie, we can assume the residue is
	 * zero.
	 */
	if (cookie != current_desc->vd.tx.cookie) {
		list_for_each_entry(desc, &channel->ld_free, node) {
			if (cookie == desc->vd.tx.cookie)
				return 0;
		}

		list_for_each_entry(desc, &channel->ld_queue, node) {
			if (cookie == desc->vd.tx.cookie)
				return desc->len;
		}

		list_for_each_entry(desc, &channel->ld_active, node) {
			if (cookie == desc->vd.tx.cookie)
				return desc->len;
		}

		/*
		 * No descriptor found for the cookie, there's thus no residue.
		 * This shouldn't happen if the calling driver passes a correct
		 * cookie value.
		 */
		WARN(1, "No descriptor for cookie!");
		return 0;
	}

	/*
	 * We need to read two registers. Make sure the hardware does not move
	 * to next lmdesc while reading the current lmdesc. Trying it 3 times
	 * should be enough: initial read, retry, retry for the paranoid.
	 */
	for (i = 0; i < 3; i++) {
		crla = rz_dmac_ch_readl(channel, CRLA, 1);
		crtb = rz_dmac_ch_readl(channel, CRTB, 1);
		/* Still the same? */
		if (crla == rz_dmac_ch_readl(channel, CRLA, 1))
			break;
	}

	WARN_ONCE(i >= 3, "residue might not be continuous!");

	/*
	 * Calculate number of bytes transferred in processing virtual descriptor.
	 * One virtual descriptor can have many lmdesc.
	 */
	return crtb + rz_dmac_calculate_residue_bytes_in_vd(channel, crla);
}