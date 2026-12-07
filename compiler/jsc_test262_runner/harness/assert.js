// The compiler is not yet able to compile the whole
// assert.js and sta.js files.

var assert = {};

assert._isSameValue = function (a, b) {
  if (a === b) {
    return a !== 0 || 1 / a === 1 / b;
  }

  return a !== a && b !== b;
};

assert.notSameValue = function (actual, expected) {
  if (!assert._isSameValue(actual, expected)) {
    return;
  }

  process.exit(1);
};

assert.sameValue = function (actual, expected) {
  if (assert._isSameValue(actual, expected)) {
    return;
  }

  process.exit(1);
};
