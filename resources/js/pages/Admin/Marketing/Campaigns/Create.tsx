import { MarketingForm } from '../../../../components/admin/MarketingCrud';
import { campaignsResource } from '../../../../components/admin/marketingResources';

export default function Create() {
    return <MarketingForm resource={campaignsResource} />;
}
