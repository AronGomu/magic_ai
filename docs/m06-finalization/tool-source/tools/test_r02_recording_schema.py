"""Report the schema of verified inputs without relabeling historical records."""
import unittest
from verify_r02_complete import recording_schema


class RecordingSchemaTests(unittest.TestCase):
    def test_reports_actual_uniform_input_schema(self):
        for schema in (42, 43, 44):
            self.assertEqual(recording_schema([{'schema': schema}] * 2), schema)

    def test_rejects_mixed_empty_and_invalid_headers(self):
        for schemas in ([], [42, 43], [0], [-1], [True], [1, True], ['43']):
            with self.subTest(schemas=schemas), self.assertRaises(ValueError):
                recording_schema({'schema': s} for s in schemas)


if __name__ == '__main__':
    unittest.main()
