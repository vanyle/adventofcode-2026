#include <chrono>
#include <iostream>
#include <span>
#include <sstream>
#include <string>
#include <ranges>

using namespace std;

string Run(const string& input) {
  uint16_t countInstructions = 0;
  array<char, 8> rememberMarks;
  for (const auto line : views::split(input, '\n')) {
    int8_t shift = 0;
    auto beginning= line.begin();
    auto ending = line.end();
    while (++shift) {
      for (uint8_t idx = 0; idx < shift; idx ++) {
        rememberMarks[idx] = 0;
      }
      int8_t idx = 0;
      auto ch = beginning;
      auto shifted_ch = beginning + shift - 1;
      while (++shifted_ch != ending) {
        if (*ch != *shifted_ch) {
          if (*ch == '?' || *shifted_ch == '?') {
            char missingCh = (*ch - '?') ? *ch : *shifted_ch;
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
      if (shifted_ch == ending) break;
    }
    countInstructions += shift;
  }
  return to_string(static_cast<int>(countInstructions));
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
