#include <chrono>
#include <cmath>
#include <iostream>
#include <span>
#include <sstream>
#include <string>


using namespace std;

long long creationalStep(long long  stringLength) {
  return ceil(-0.5 + sqrt(-15.75 + 2*stringLength));
}

long long lengthFromStep(long long step) {
  return 8 + (step * step + step) / 2 ;
}

string Run(const string& input) {
  array<char,8> passwordSeed {};
  int i = 6;
  int pgLength = 0;
  while (input[i] != '\n') {
    passwordSeed[pgLength++] = input[i++];
  }
  i += 17;
  long long startPassword = 0;
  while (input[i] != '\n') {
    startPassword = startPassword * 10 + input[i++] - '0';
  }
  i += 18;
  size_t lengthPassword = 0;
  while (input[i] != 0) {
    lengthPassword = lengthPassword * 10 + input[i++] - '0';
  }
  startPassword += 100000000000000;
  vector<long long> passwordIdx {};
  passwordIdx.reserve(lengthPassword);

  
  long long limit = passwordSeed.size();
  for (size_t i = 0; i <= lengthPassword; i ++) {
    passwordIdx.push_back(startPassword + i);   
    while (passwordIdx[i] > limit) {
      long long idxOld = passwordIdx[i];
      long long step = creationalStep(idxOld);
      long long l_s = lengthFromStep(step);
      long long l_s_1 = lengthFromStep(step - 1);
      long long delta = l_s - idxOld;
      passwordIdx[i] = passwordIdx[i] - l_s_1 + 2 * delta;
    }
  }
  array<char, 16> passwordAnswer {};
  for (int i = 0 ; i < 16; i ++) {
    passwordAnswer[i] = passwordSeed[passwordIdx[i] - 1];
  }
  return string(passwordAnswer.data(), lengthPassword);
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
