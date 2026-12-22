import CustomerGroupForm from '../../../components/admin/CustomerGroupForm';
import AdminLayout from '../../../layouts/AdminLayout';
import type { CustomerGroup, GroupPriceRule, Product } from '../../../types';

type Props = {
    group: CustomerGroup;
    prices: GroupPriceRule[];
    products: Pick<Product, 'id' | 'name' | 'slug' | 'price_cents'>[];
};

export default function Edit({ group, prices, products }: Props) {
    return (
        <AdminLayout title={`Edit ${group.name}`} active="customer-groups">
            <CustomerGroupForm group={group} prices={prices} products={products} />
        </AdminLayout>
    );
}
