#include "airoha_alloc_gdm_port_shim.h"
static int airoha_alloc_gdm_port(struct airoha_eth *eth,
				 struct device_node *np)
{
	const __be32 *id_ptr = of_get_property(np, "reg", NULL);
	struct airoha_gdm_port *port;
	struct device_node *node;
	int err, nbq, p, d = 0;
	u32 id;

	if (!id_ptr) {
		dev_err(eth->dev, "missing gdm port id\n");
		return -EINVAL;
	}

	id = be32_to_cpup(id_ptr);
	p = id - 1;

	if (!id || id > ARRAY_SIZE(eth->ports)) {
		dev_err(eth->dev, "invalid gdm port id: %d\n", id);
		return -EINVAL;
	}

	if (eth->ports[p]) {
		dev_err(eth->dev, "duplicate gdm port id: %d\n", id);
		return -EINVAL;
	}

	port = devm_kzalloc(eth->dev, sizeof(*port), GFP_KERNEL);
	if (!port)
		return -ENOMEM;

	port->id = id;
	spin_lock_init(&port->stats_lock);
	eth->ports[p] = port;

	err = airoha_metadata_dst_alloc(port);
	if (err)
		return err;

	/* Default nbq value to ensure backward compatibility */
	nbq = id == AIROHA_GDM3_IDX && airoha_is_7581(eth) ? 4 : 0;

	for_each_child_of_node(np, node) {
		/* Multiple external serdes connected to the FE GDM port via an
		 * external arbiter.
		 */
		const __be32 *nbq_ptr;

		if (!of_device_is_compatible(node, "airoha,eth-port"))
			continue;

		d++;
		if (!of_device_is_available(node))
			continue;

		nbq_ptr = of_get_property(node, "reg", NULL);
		if (!nbq_ptr) {
			dev_err(eth->dev, "missing nbq id\n");
			of_node_put(node);
			return -EINVAL;
		}

		/* Verify the provided nbq parameter is valid */
		nbq = be32_to_cpup(nbq_ptr);
		err = eth->soc->ops.get_sport(port, nbq);
		if (err < 0) {
			of_node_put(node);
			return err;
		}

		err = airoha_alloc_gdm_device(eth, port, nbq, node);
		if (err) {
			of_node_put(node);
			return err;
		}
	}

	return !d ? airoha_alloc_gdm_device(eth, port, nbq, np) : 0;
}