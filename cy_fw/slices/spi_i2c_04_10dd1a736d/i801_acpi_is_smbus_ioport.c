#include "i801_acpi_is_smbus_ioport_shim.h"
static bool i801_acpi_is_smbus_ioport(const struct i801_priv *priv,
				      acpi_physical_address address)
{
	return address >= pci_resource_start(priv->pci_dev, SMBBAR) &&
	       address <= pci_resource_end(priv->pci_dev, SMBBAR);
}