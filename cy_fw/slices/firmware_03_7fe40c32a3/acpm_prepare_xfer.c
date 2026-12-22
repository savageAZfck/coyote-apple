#include "acpm_prepare_xfer_shim.h"
static void acpm_prepare_xfer(struct acpm_chan *achan,
			      const struct acpm_xfer *xfer)
{
	struct acpm_rx_data *rx_data;
	u32 *txd = (u32 *)xfer->txd;

	/*
	 * Prevent chan->seqnum from being re-used.
	 * test_and_set_bit_lock() provides formal LKMM Acquire semantics.
	 * It pairs with the RX thread's clear_bit_unlock() to ensure the CPU
	 * does not speculatively execute the rx_data buffer wipe (memset)
	 * before the sequence number is safely claimed.
	 */
	do {
		if (++achan->seqnum == ACPM_SEQNUM_MAX)
			achan->seqnum = 1;
		/* Flag the index based on seqnum. (seqnum: 1~63, bitmap: 0~62) */
	} while (test_and_set_bit_lock(achan->seqnum - 1, achan->bitmap_seqnum));

	txd[0] |= FIELD_PREP(ACPM_PROTOCOL_SEQNUM, achan->seqnum);

	/* Clear data for upcoming responses */
	rx_data = &achan->rx_data[achan->seqnum - 1];
	rx_data->completed = false;
	memset(rx_data->cmd, 0, sizeof(*rx_data->cmd) * rx_data->n_cmd);
	/* zero means no response expected */
	rx_data->rxcnt = xfer->rxcnt;
}