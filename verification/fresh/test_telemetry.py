#!/usr/bin/env python3
from copy import deepcopy
import unittest
from telemetry import single_turn


def trial():
    return [dict(type='thread.started', thread_id='fresh'), dict(type='turn.started'),
            dict(type='item.completed', item=dict(type='agent_message', text='local answer')),
            dict(type='turn.completed', usage=dict(input_tokens=100, cached_input_tokens=25, output_tokens=40))]


class TelemetryTests(unittest.TestCase):
    def test_known(self):
        r = single_turn(trial())
        for k, v in dict(tokens_total=140, cached_input=25, uncached_input=75, output_tokens=40).items():
            self.assertEqual(r[k], v)

    def test_not_model_self_reported(self):
        e = trial()[:-1]
        e[-1]["item"]["text"] = '{"tokens_total":123}'
        with self.assertRaises(ValueError): single_turn(e)

    def test_negative_or_wrong_usage(self):
        for key, bad in [('input_tokens', -1), ('cached_input_tokens', 101), ('output_tokens', True), ('output_tokens', -1), ('total_tokens', 165)]:
            with self.subTest(field=key, value=bad):
                e = deepcopy(trial()); e[-1]['usage'][key] = bad
                with self.assertRaises(ValueError): single_turn(e)

    def test_missing_counter_not_zero(self):
        e = trial(); del e[-1]['usage']['cached_input_tokens']
        with self.assertRaises(ValueError): single_turn(e)

    def test_duplicate_resume_and_failed(self):
        e = trial()
        invalid = [e+e, [*e, dict(type='turn.failed')], e[1:], [e[1], e[0], *e[2:]]]
        for x in invalid:
            with self.subTest(events=x):
                with self.assertRaises(ValueError): single_turn(x)


if __name__ == '__main__': unittest.main()
