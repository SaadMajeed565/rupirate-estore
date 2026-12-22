import { MarketingForm } from '../../../../components/admin/MarketingCrud';
import { subscribersResource } from '../../../../components/admin/marketingResources';

export default function Create() {
    return <MarketingForm resource={subscribersResource} />;
}
