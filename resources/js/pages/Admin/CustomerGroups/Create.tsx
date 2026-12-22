import CustomerGroupForm from '../../../components/admin/CustomerGroupForm';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Product } from '../../../types';

type Props = { products: Pick<Product, 'id' | 'name' | 'slug' | 'price_cents'>[] };

export default function Create({ products }: Props) {
    return (
        <AdminLayout title="New customer group" active="customer-groups">
            <CustomerGroupForm products={products} />
        </AdminLayout>
    );
}
