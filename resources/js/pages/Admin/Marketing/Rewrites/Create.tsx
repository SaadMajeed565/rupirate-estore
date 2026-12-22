import { MarketingForm } from '../../../../components/admin/MarketingCrud';
import { rewritesResource } from '../../../../components/admin/marketingResources';

export default function Create() {
    return <MarketingForm resource={rewritesResource} />;
}
