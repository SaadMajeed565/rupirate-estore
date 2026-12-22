import { MarketingForm } from '../../../../components/admin/MarketingCrud';
import { synonymsResource } from '../../../../components/admin/marketingResources';
import type { SearchSynonym } from '../../../../types';

export default function Edit({ synonym }: { synonym: SearchSynonym }) {
    return <MarketingForm resource={synonymsResource} record={synonym} />;
}
