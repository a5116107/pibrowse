# SPDX-License-Identifier: AGPL-3.0-or-later

"""Verify that concurrent Windows Blink generators use a bounded worker pool."""

import importlib.util
from pathlib import Path
import sys
import types
import unittest
from unittest import mock


CORE = Path(__file__).resolve().parents[1]
TASK_QUEUE = (
    CORE
    / "src"
    / "third_party"
    / "blink"
    / "renderer"
    / "bindings"
    / "scripts"
    / "bind_gen"
    / "task_queue.py"
)
PACKAGE = "pibrowse_blink_pool_fixture"


class BlinkBindingPoolAcceptance(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        package = types.ModuleType(PACKAGE)
        package.__path__ = []
        initializer = types.ModuleType(f"{PACKAGE}.package_initializer")
        initializer.package_initializer = lambda: types.SimpleNamespace(init=None)
        cls.modules = {
            PACKAGE: package,
            f"{PACKAGE}.package_initializer": initializer,
        }
        with mock.patch.dict(sys.modules, cls.modules):
            spec = importlib.util.spec_from_file_location(
                f"{PACKAGE}.task_queue", TASK_QUEUE
            )
            cls.task_queue_module = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(cls.task_queue_module)

    def make_queue(self, cpu_count):
        pool = object()
        with (
            mock.patch.object(self.task_queue_module.sys, "platform", "win32"),
            mock.patch.object(
                self.task_queue_module.multiprocessing,
                "cpu_count",
                return_value=cpu_count,
            ),
            mock.patch.object(
                self.task_queue_module.multiprocessing,
                "Pool",
                return_value=pool,
            ) as make_pool,
        ):
            queue = self.task_queue_module.TaskQueue()
        return queue, pool, make_pool

    def test_large_windows_cpu_count_does_not_create_one_worker_per_cpu(self):
        queue, pool, make_pool = self.make_queue(20)

        self.assertEqual(queue._pool_size, 4)
        self.assertIs(queue._pool, pool)
        self.assertEqual(make_pool.call_args.args[0], 4)

    def test_windows_pool_never_exceeds_cpu_count_on_small_hosts(self):
        queue, pool, make_pool = self.make_queue(2)

        self.assertEqual(queue._pool_size, 2)
        self.assertIs(queue._pool, pool)
        self.assertEqual(make_pool.call_args.args[0], 2)


if __name__ == "__main__":
    unittest.main()
