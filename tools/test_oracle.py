import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch, Mock
import normalize_oracle as oracle

class OracleTests(unittest.TestCase):
    def test_rate_limit_stops_and_saves_checkpoint(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            source = root/'docs/GRILL_2026_11_14_rust_mtg/legacy-scope'
            source.mkdir(parents=True)
            (source/'provisional-card-names.txt').write_text('Alpha\nBeta\n')
            response = Mock(status_code=429, content=b'{"object":"error"}', headers={'Retry-After':'60'})
            session = Mock(headers={})
            session.get.return_value = response
            with patch.object(oracle,'ROOT',root), patch.object(oracle,'OUT',root/'data/oracle'), patch.object(oracle.requests,'Session',return_value=session), patch.object(oracle.time,'sleep'):
                result = oracle.run()
            self.assertEqual(session.get.call_count,1)
            self.assertFalse(result['acquisition_complete'])
            self.assertIn('rate_limit',result['failures'][0])
            self.assertEqual(json.loads((root/'data/oracle/catalog.json').read_text()),result)
    def test_offline_never_requests_and_records_missing_names(self):
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp)
            source=root/'docs/GRILL_2026_11_14_rust_mtg/legacy-scope'
            source.mkdir(parents=True)
            (source/'provisional-card-names.txt').write_text('Missing\n')
            session=Mock(headers={})
            with patch.object(oracle,'ROOT',root), patch.object(oracle,'OUT',root/'data/oracle'), patch.object(oracle.requests,'Session',return_value=session):
                result=oracle.run(offline=True)
            session.get.assert_not_called()
            self.assertFalse(result['acquisition_complete'])
            self.assertEqual(result['failures'][0]['name'],'Missing')
if __name__=='__main__':unittest.main()
