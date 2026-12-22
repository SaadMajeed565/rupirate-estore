import { MarketingForm } from '../../../../components/admin/MarketingCrud';
import { synonymsResource } from '../../../../components/admin/marketingResources';

export default function Create() {
    return <MarketingForm resource={synonymsResource} />;
}
