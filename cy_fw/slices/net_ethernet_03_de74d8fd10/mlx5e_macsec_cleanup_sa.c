#include "mlx5e_macsec_cleanup_sa_shim.h"
static void mlx5e_macsec_cleanup_sa(struct mlx5e_macsec *macsec,
				    struct mlx5e_macsec_sa *sa, bool is_tx,
				    struct net_device *netdev, u32 fs_id)
{
	mlx5e_macsec_cleanup_sa_fs(macsec, sa, is_tx, netdev, fs_id);
	mlx5e_macsec_destroy_object(macsec->mdev, sa->macsec_obj_id);
}