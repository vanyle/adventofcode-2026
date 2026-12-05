#include <chrono>
#include <iostream>
#include <span>
#include <sstream>
#include <string>
#include <ranges>
#include <algorithm>

using namespace std;


string Run(string input) {
  std::erase(input, '\n');
  array<char, 2048> rememberMarks;
  uint16_t shift = 6;
  uint16_t ending = input.size();
  while (++shift) {
    uint16_t ch = 0;
    for (uint16_t idx = 0; idx < shift; idx ++) {
      rememberMarks[idx] = 0;
    }
    uint16_t idx = 0;
    uint16_t limit = ending - shift;
    while (ch < limit) {
      if (input[ch] != input[ch + shift]) {
        if (input[ch] == '?' || input[ch + shift] == '?') {
          char missingCh = (input[ch] - '?') ? input[ch] : input[ch + shift];
          if (!rememberMarks[idx] || rememberMarks[idx] == missingCh) {
            rememberMarks[idx] = missingCh;
            ch ++;
            if (++idx >= shift) idx = 0;
            continue;
          }
        }
        break;
      }
      ch ++;
      if (++idx >= shift) idx = 0;
    }
    if (ch + shift == ending) return to_string(shift);
  }
  return "";
}

int main(int argc, char* argv[]) {
  if (argc < 2) {
    cout << "Missing one argument" << endl;
    exit(1);
  }
  auto args = span(argv, static_cast<size_t>(argc));

  auto start = chrono::high_resolution_clock::now();
  auto answer = Run(args[1]);
  auto end = chrono::high_resolution_clock::now();

  cout << "_duration:"
            << chrono::duration<float, milli>(end - start).count()
            << "\n";

  cout << answer << "\n";
  return 0;
}
