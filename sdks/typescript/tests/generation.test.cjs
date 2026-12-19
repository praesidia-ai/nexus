const assert = require('node:assert/strict');
const { test } = require('node:test');
const { NexusClient } = require('../dist');

test('generate returns the completion summary', async (t) => {
  const summary = {
    type: 'complete',
    project_id: 'project-1',
    project_name: 'Todo',
    taste_score: 84,
    files_count: 3,
    duration_ms: 1234,
    app_url: null,
  };
  t.mock.method(globalThis, 'fetch', async (url, options) => {
    assert.equal(url, 'http://localhost:8020/oneshot/sync');
    assert.equal(options.method, 'POST');
    assert.deepEqual(JSON.parse(options.body), { description: 'Build a todo app' });
    return new Response(JSON.stringify({ summary, events: [{ type: 'progress' }, summary] }));
  });
  const client = new NexusClient('http://localhost:8020', 'test-key');
  const { type, ...expected } = summary;
  assert.deepEqual(await client.generate('Build a todo app'), { ...expected, app_url: undefined });
});

test('generate reports a fatal error', async (t) => {
  const summary = { type: 'error', phase: 'build', message: 'Build failed', fatal: true };
  t.mock.method(globalThis, 'fetch', async () =>
    new Response(JSON.stringify({ summary, events: [summary] })));
  const client = new NexusClient('http://localhost:8020', 'test-key');
  await assert.rejects(client.generate('Build a todo app'), /Build failed/);
});

test('generate rejects an unknown summary', async (t) => {
  t.mock.method(globalThis, 'fetch', async () =>
    new Response(JSON.stringify({ summary: { type: 'unknown' }, events: [] })));
  const client = new NexusClient('http://localhost:8020', 'test-key');
  await assert.rejects(client.generate('Build a todo app'), /Generation did not complete/);
});
