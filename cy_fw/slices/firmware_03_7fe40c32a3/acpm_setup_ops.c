#include "acpm_setup_ops_shim.h"
static void acpm_setup_ops(struct acpm_info *acpm)
{
	struct acpm_dvfs_ops *dvfs_ops = &acpm->handle.ops.dvfs_ops;
	struct acpm_pmic_ops *pmic_ops = &acpm->handle.ops.pmic_ops;

	dvfs_ops->set_rate = acpm_dvfs_set_rate;
	dvfs_ops->get_rate = acpm_dvfs_get_rate;

	pmic_ops->read_reg = acpm_pmic_read_reg;
	pmic_ops->bulk_read = acpm_pmic_bulk_read;
	pmic_ops->write_reg = acpm_pmic_write_reg;
	pmic_ops->bulk_write = acpm_pmic_bulk_write;
	pmic_ops->update_reg = acpm_pmic_update_reg;
}