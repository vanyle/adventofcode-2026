#include <algorithm>
#include <chrono>
#include <iostream>
#include <span>
#include <sstream>
#include <string>
#include <thread>


using namespace std;

void countSquares(const string& input, const vector<pair<uint8_t, uint8_t>>& hashtags_positions, uint16_t& res, size_t idx_min, size_t idx_max) {
  int count_squares = 0;
  for (size_t i = idx_min; i < idx_max; i ++) {
    auto [row, col] = hashtags_positions[i];
    uint8_t max_rotation = min(col, static_cast<uint8_t>(140-row));
    for (uint8_t rotation = 0; rotation <= max_rotation; rotation ++) {
        uint8_t shift = 0;
        uint8_t limit = min(141 - row - rotation, 141 - col);
        while (++shift < limit) {
          count_squares += !((input[(row + rotation)*142 + col + shift] - '#')
          || (input[(row + shift + rotation)*142 + col + shift - rotation] - '#')
          || (input[(row + shift)*142 + col - rotation] - '#'));
        }
    }
  }
  res = count_squares;
}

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
  unsigned int threads_count = min(static_cast<unsigned int>(8), thread::hardware_concurrency());
  vector<uint16_t> outputs (threads_count);
  vector<thread> threads;
  size_t begin = 0;
  size_t next = hashtags_positions.size() / threads_count;
  size_t end = hashtags_positions.size();
  for (size_t i = 1; i < threads_count; i++) {
    threads.emplace_back(countSquares, cref(input), cref(hashtags_positions), ref(outputs[i-1]), begin, begin + next);
    begin += next;
  }
  threads.emplace_back(countSquares, cref(input), cref(hashtags_positions), ref(outputs[threads_count - 1]), begin, end);
  for (size_t i = 0; i < threads_count; i++) {
      if (threads[i].joinable()) threads[i].join();
  }
  for (size_t i = 0; i < threads_count; i++) {
    count_squares += outputs[i];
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
