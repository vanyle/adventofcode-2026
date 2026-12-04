#include <algorithm>
#include <chrono>
#include <iostream>
#include <span>
#include <sstream>
#include <string>
#include <thread>


using namespace std;


string Run(const string& input) {
  vector<pair<uint8_t, uint8_t>> hashtags_positions {};
  hashtags_positions.reserve(1700);
  for (uint8_t row = 0; row < 140; row ++) {
    for (uint8_t col = 0; col < 140; col ++) {
      if (!(input[row*142 + col] - '#')) {
        hashtags_positions.push_back({row, col});
      }
    }
  }
  uint16_t count_squares = 0;
    for (auto& [row, col] : hashtags_positions) {
      uint8_t max_rotation = min(col, static_cast<uint8_t>(141-row));
      for (uint8_t rotation = 0; rotation <= max_rotation; rotation ++) {
          uint8_t shift_curr = 0;
          uint8_t limit = min(141 - row - rotation, 141 - col);
          while (++shift_curr < limit) {
            count_squares += !(input[(row + rotation)*142 + col + shift_curr] - '#')&& !(input[(row + shift_curr + rotation)*142 + col + shift_curr - rotation] - '#') && !(input[(row + shift_curr)*142 + col - rotation] - '#');
          }
      }
    }
  return to_string(static_cast<int>(count_squares));
}

int main(int argc, char* argv[]) {
  if (argc < 2) {
    std::cout << "Missing one argument" << std::endl;
    exit(1);
  }
  auto args = std::span(argv, static_cast<size_t>(argc));

  auto start = std::chrono::high_resolution_clock::now();
  auto answer = Run(args[1]);
  auto end = std::chrono::high_resolution_clock::now();

  std::cout << "_duration:"
            << std::chrono::duration<float, std::milli>(end - start).count()
            << "\n";

  std::cout << answer << "\n";
  return 0;
}
